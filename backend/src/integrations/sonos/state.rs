use super::SonosGroup;
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::{ObservedCapability, upnp},
};
use anyhow::{Context, Result};
use std::collections::HashMap;

pub async fn observe(
    client: &reqwest::Client,
    player: &upnp::UpnpDevice,
    coordinator: &upnp::UpnpDevice,
    group: &SonosGroup,
) -> Result<Vec<ObservedCapability>> {
    ensure_player_reachable(client, player).await?;
    let mut observations = upnp::observe(client, player).await;
    observations.retain(|observation| {
        matches!(
            observation.kind,
            CapabilityKind::Connectivity | CapabilityKind::MediaVolume | CapabilityKind::MediaMuted
        ) || observation.name.as_deref() == Some("Device type")
    });
    let mut transport = upnp::observe(client, coordinator).await;
    transport.retain(|observation| {
        matches!(
            observation.kind,
            CapabilityKind::MediaState
                | CapabilityKind::MediaSource
                | CapabilityKind::MediaPosition
                | CapabilityKind::Duration
        )
    });
    for observation in &mut transport {
        if observation.kind == CapabilityKind::MediaPosition {
            observation.writable = true;
        }
    }
    observations.extend(transport);
    add_group_observations(player, group, &mut observations);
    add_transport_details(client, coordinator, &mut observations).await;
    add_rendering_details(client, player, &mut observations).await;
    add_queue_count(client, coordinator, &mut observations).await;
    Ok(observations)
}

async fn ensure_player_reachable(
    client: &reqwest::Client,
    player: &upnp::UpnpDevice,
) -> Result<()> {
    let service = player
        .rendering_control_service()
        .context("Sonos player has no RenderingControl service")?;
    upnp::soap_action(
        client,
        service,
        "GetVolume",
        &[("InstanceID", "0"), ("Channel", "Master")],
    )
    .await
    .context("Sonos player did not answer a rendering-state request")?;
    Ok(())
}

fn add_group_observations(
    player: &upnp::UpnpDevice,
    group: &SonosGroup,
    observations: &mut Vec<ObservedCapability>,
) {
    let uid = super::canonical_uid(&player.udn).unwrap_or_default();
    let members = group
        .members
        .iter()
        .filter(|member| !member.invisible)
        .map(|member| member.name.clone())
        .collect::<Vec<_>>();
    if !members.is_empty() {
        observations.push(observation(
            "Group members",
            CapabilityKind::MediaGroup,
            CapabilityValue::TextList(members.clone()),
            false,
            members,
        ));
    }
    observations.push(observation(
        "Group coordinator",
        CapabilityKind::MediaCoordinator,
        CapabilityValue::Boolean(uid == group.coordinator),
        false,
        vec![],
    ));
}

async fn add_transport_details(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
    observations: &mut Vec<ObservedCapability>,
) {
    let Some(service) = device.av_transport_service() else {
        return;
    };
    if let Ok(values) =
        upnp::soap_action(client, service, "GetPositionInfo", &[("InstanceID", "0")]).await
    {
        add_track_metadata(&values, observations);
    }
    if let Ok(values) = upnp::soap_action(
        client,
        service,
        "GetTransportSettings",
        &[("InstanceID", "0")],
    )
    .await
        && let Some(mode) = values.get("PlayMode").filter(|mode| !mode.is_empty())
    {
        observations.push(observation(
            "Play mode",
            CapabilityKind::MediaPlayMode,
            CapabilityValue::Text(mode.to_ascii_lowercase()),
            true,
            play_modes(),
        ));
    }
    if let Ok(values) =
        upnp::soap_action(client, service, "GetCrossfadeMode", &[("InstanceID", "0")]).await
        && let Some(enabled) = values.get("CrossfadeMode").and_then(|value| boolean(value))
    {
        observations.push(observation(
            "Crossfade",
            CapabilityKind::MediaCrossfade,
            CapabilityValue::Boolean(enabled),
            true,
            vec![],
        ));
    }
}

fn add_track_metadata(
    values: &HashMap<String, String>,
    observations: &mut Vec<ObservedCapability>,
) {
    let Some(item) = values
        .get("TrackMetaData")
        .and_then(|metadata| upnp::parse_didl(metadata).ok())
        .and_then(|items| items.into_iter().next())
    else {
        return;
    };
    for (name, kind, value) in [
        ("Title", CapabilityKind::MediaTitle, Some(item.title)),
        ("Artist", CapabilityKind::MediaArtist, item.artist),
        ("Album", CapabilityKind::MediaAlbum, item.album),
    ] {
        if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
            observations.push(observation(
                name,
                kind,
                CapabilityValue::Text(value),
                false,
                vec![],
            ));
        }
    }
}

async fn add_rendering_details(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
    observations: &mut Vec<ObservedCapability>,
) {
    let Some(service) = device.rendering_control_service() else {
        return;
    };
    let arguments = [("InstanceID", "0"), ("Channel", "Master")];
    for (action, field, name, kind) in [
        ("GetBass", "CurrentBass", "Bass", CapabilityKind::AudioBass),
        (
            "GetTreble",
            "CurrentTreble",
            "Treble",
            CapabilityKind::AudioTreble,
        ),
    ] {
        if let Ok(values) = upnp::soap_action(client, service, action, &arguments).await
            && let Some(value) = values
                .get(field)
                .and_then(|value| value.parse::<f64>().ok())
                .filter(|value| value.is_finite() && (-10.0..=10.0).contains(value))
        {
            observations.push(observation(
                name,
                kind,
                CapabilityValue::Number(value),
                true,
                vec![],
            ));
        }
    }
    for (action, field, name, kind) in [
        (
            "GetLoudness",
            "CurrentLoudness",
            "Loudness",
            CapabilityKind::AudioLoudness,
        ),
        (
            "GetNightMode",
            "CurrentNightMode",
            "Night sound",
            CapabilityKind::AudioNightSound,
        ),
        (
            "GetDialogLevel",
            "CurrentDialogLevel",
            "Speech enhancement",
            CapabilityKind::AudioSpeechEnhancement,
        ),
    ] {
        if let Ok(values) = upnp::soap_action(client, service, action, &arguments).await
            && let Some(value) = values.get(field).and_then(|value| boolean(value))
        {
            observations.push(observation(
                name,
                kind,
                CapabilityValue::Boolean(value),
                true,
                vec![],
            ));
        }
    }
}

async fn add_queue_count(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
    observations: &mut Vec<ObservedCapability>,
) {
    if let Ok(queue) = upnp::browse_media_server(
        client,
        device,
        "Q:0",
        0,
        1,
        None,
        crate::DlnaSortOrder::Default,
    )
    .await
    {
        observations.push(observation(
            "Queue",
            CapabilityKind::MediaQueueCount,
            CapabilityValue::Number(f64::from(queue.total_matches)),
            false,
            vec![],
        ));
    }
}

fn observation(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: None,
        writable,
        options,
    }
}

fn boolean(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "on" => Some(true),
        "0" | "false" | "off" => Some(false),
        _ => None,
    }
}

fn play_modes() -> Vec<String> {
    [
        "normal",
        "repeat_all",
        "repeat_one",
        "shuffle",
        "shuffle_norepeat",
        "shuffle_repeat_one",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_metadata_becomes_typed_media_capabilities() {
        let mut values = HashMap::new();
        values.insert(
            "TrackMetaData".into(),
            r#"<DIDL-Lite xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:upnp="urn:schemas-upnp-org:metadata-1-0/upnp/"><item id="1" parentID="Q:0"><dc:title>Teardrop</dc:title><upnp:artist>Massive Attack</upnp:artist><upnp:album>Mezzanine</upnp:album><upnp:class>object.item.audioItem.musicTrack</upnp:class></item></DIDL-Lite>"#.into(),
        );
        let mut observations = Vec::new();
        add_track_metadata(&values, &mut observations);
        assert_eq!(observations.len(), 3);
        assert_eq!(observations[0].kind, CapabilityKind::MediaTitle);
        assert_eq!(
            observations[1].value,
            CapabilityValue::Text("Massive Attack".into())
        );
    }

    #[test]
    fn parses_sonos_boolean_and_exposes_every_play_mode() {
        assert_eq!(boolean("ON"), Some(true));
        assert_eq!(boolean("0"), Some(false));
        assert_eq!(boolean("maybe"), None);
        assert!(play_modes().contains(&"shuffle_repeat_one".into()));
    }
}

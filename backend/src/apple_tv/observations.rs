use super::AppleTvState;
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(crate) fn observations(state: &AppleTvState) -> Vec<ObservedCapability> {
    let mut values = core_observations(state);
    append_optional_controls(&mut values, state);
    append_media_metadata(&mut values, state);
    if let Some(version) = &state.device.version {
        optional_text(
            &mut values,
            "Software version",
            CapabilityKind::SettingsRevision,
            Some(version),
        );
    }
    values
}

fn core_observations(state: &AppleTvState) -> Vec<ObservedCapability> {
    let features = |name: &str| state.features.iter().any(|feature| feature == name);
    vec![
        observed(
            "Available",
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(state.available),
            false,
            None,
            vec![],
        ),
        observed(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(state.power.as_deref() != Some("off")),
            features("turnon") || features("turnoff"),
            None,
            vec![],
        ),
        observed(
            "Playback",
            CapabilityKind::MediaState,
            CapabilityValue::Text(state.playback.clone()),
            media_commands_available(state),
            None,
            ["play", "pause", "stop", "previous", "next"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
        ),
        observed(
            "Remote",
            CapabilityKind::RemoteCommand,
            CapabilityValue::Text("idle".into()),
            features("select"),
            None,
            remote_options(),
        ),
    ]
}

fn append_optional_controls(values: &mut Vec<ObservedCapability>, state: &AppleTvState) {
    let features = |name: &str| state.features.iter().any(|feature| feature == name);
    if let Some(volume) = state.volume {
        values.push(observed(
            "Volume",
            CapabilityKind::MediaVolume,
            CapabilityValue::Number(volume),
            features("setvolume"),
            Some("%"),
            vec![],
        ));
    }
    if let Some(app) = &state.app_name {
        values.push(observed(
            "Application",
            CapabilityKind::MediaSource,
            CapabilityValue::Text(app.clone()),
            features("launchapp"),
            None,
            state.apps.iter().map(|app| app.name.clone()).collect(),
        ));
    }
    optional_number(
        values,
        "Position",
        CapabilityKind::MediaPosition,
        state.position_seconds,
        features("setposition"),
    );
    optional_number(
        values,
        "Duration",
        CapabilityKind::Duration,
        state.duration_seconds,
        false,
    );
}

fn append_media_metadata(values: &mut Vec<ObservedCapability>, state: &AppleTvState) {
    optional_text(
        values,
        "Title",
        CapabilityKind::MediaTitle,
        state.title.as_deref(),
    );
    optional_text(
        values,
        "Artist",
        CapabilityKind::MediaArtist,
        state.artist.as_deref(),
    );
    optional_text(
        values,
        "Album",
        CapabilityKind::MediaAlbum,
        state.album.as_deref(),
    );
}

fn media_commands_available(state: &AppleTvState) -> bool {
    state
        .features
        .iter()
        .any(|feature| matches!(feature.as_str(), "play" | "pause" | "stop"))
}

fn remote_options() -> Vec<String> {
    [
        "home",
        "home_hold",
        "menu",
        "top_menu",
        "up",
        "down",
        "left",
        "right",
        "select",
        "play_pause",
        "skip_forward",
        "skip_backward",
        "volume_up",
        "volume_down",
        "power_on",
        "power_off",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn optional_text(
    values: &mut Vec<ObservedCapability>,
    name: &str,
    kind: CapabilityKind,
    value: Option<&str>,
) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        values.push(observed(
            name,
            kind,
            CapabilityValue::Text(value.into()),
            false,
            None,
            vec![],
        ));
    }
}

fn optional_number(
    values: &mut Vec<ObservedCapability>,
    name: &str,
    kind: CapabilityKind,
    value: Option<f64>,
    writable: bool,
) {
    if let Some(value) = value {
        values.push(observed(
            name,
            kind,
            CapabilityValue::Number(value),
            writable,
            Some("s"),
            vec![],
        ));
    }
}

fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    writable: bool,
    unit: Option<&str>,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apple_tv::{AppleTvApp, AppleTvDevice};

    fn state() -> AppleTvState {
        AppleTvState {
            device: AppleTvDevice {
                identifier: "tv".into(),
                identifiers: vec!["tv".into()],
                name: "Lounge".into(),
                address: "10.0.0.37".into(),
                model: "Apple TV 4K".into(),
                model_id: None,
                operating_system: "tvos".into(),
                version: Some("26.6".into()),
                build: None,
                mac: None,
                deep_sleep: false,
                services: vec![],
                required_pairing_protocols: vec![],
                paired: true,
            },
            available: true,
            power: Some("on".into()),
            playback: "playing".into(),
            media_type: Some("video".into()),
            title: Some("Arrival".into()),
            artist: None,
            album: None,
            series_name: None,
            position_seconds: Some(30.0),
            duration_seconds: Some(120.0),
            app_name: Some("Jellyfin".into()),
            app_identifier: Some("org.jellyfin".into()),
            volume: Some(24.0),
            apps: vec![AppleTvApp {
                name: "Jellyfin".into(),
                identifier: "org.jellyfin".into(),
            }],
            features: vec![
                "play".into(),
                "pause".into(),
                "select".into(),
                "setvolume".into(),
                "setposition".into(),
                "launchapp".into(),
            ],
        }
    }

    #[test]
    fn maps_push_metadata_and_every_control_surface() {
        let values = observations(&state());
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::MediaTitle)
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::MediaVolume && value.writable)
        );
        let remote = values
            .iter()
            .find(|value| value.kind == CapabilityKind::RemoteCommand)
            .expect("remote");
        assert!(remote.options.contains(&"home_hold".into()));
        let app = values
            .iter()
            .find(|value| value.kind == CapabilityKind::MediaSource)
            .expect("app");
        assert_eq!(app.options, ["Jellyfin"]);
    }
}

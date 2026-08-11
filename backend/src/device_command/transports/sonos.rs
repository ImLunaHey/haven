use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode,
    domain::{CapabilityKind, CapabilityValue},
    integrations::sonos::{self, SonosCommand, SonosPlayMode},
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("sonos") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let player = state
        .sonos
        .device(address)
        .await
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let command = command(&target.capability.kind, value)?;
    let destination = if coordinator_command(&target.capability.kind) {
        coordinator(state, &player).await?
    } else {
        player.clone()
    };
    let config = state.config.load().sonos.clone();
    let client = crate::integrations::upnp::client(&crate::config::UpnpConfig {
        enabled: true,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        timeout_seconds: config.timeout_seconds,
    })
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sonos::execute(&client, &destination, &command)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = %destination.name, "Sonos command failed");
            StatusCode::BAD_GATEWAY
        })?;
    crate::sonos_runtime::refresh_now(state).await;
    Ok(true)
}

async fn coordinator(
    state: &AppState,
    player: &crate::integrations::upnp::UpnpDevice,
) -> Result<crate::integrations::upnp::UpnpDevice, StatusCode> {
    let topology = state
        .sonos
        .topology()
        .await
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let uid = topology
        .coordinator_for(&player.udn)
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    state
        .sonos
        .device(&format!("sonos:{uid}"))
        .await
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)
}

fn coordinator_command(kind: &CapabilityKind) -> bool {
    matches!(
        kind,
        CapabilityKind::MediaState
            | CapabilityKind::MediaSource
            | CapabilityKind::MediaPosition
            | CapabilityKind::MediaPlayMode
            | CapabilityKind::MediaCrossfade
    )
}

fn command(kind: &CapabilityKind, value: &CapabilityValue) -> Result<SonosCommand, StatusCode> {
    match (kind, value) {
        (CapabilityKind::MediaState, CapabilityValue::Text(value)) => match value.as_str() {
            "play" | "playing" | "resume" => Ok(SonosCommand::Play),
            "pause" | "paused" => Ok(SonosCommand::Pause),
            "stop" | "stopped" | "idle" => Ok(SonosCommand::Stop),
            "next" => Ok(SonosCommand::Next),
            "previous" => Ok(SonosCommand::Previous),
            _ => Err(StatusCode::UNPROCESSABLE_ENTITY),
        },
        (CapabilityKind::MediaSource, CapabilityValue::Text(uri))
            if reqwest::Url::parse(uri)
                .is_ok_and(|url| matches!(url.scheme(), "http" | "https")) =>
        {
            Ok(SonosCommand::SetUri {
                uri: uri.clone(),
                metadata: String::new(),
            })
        }
        (CapabilityKind::MediaPosition, CapabilityValue::Number(seconds))
            if seconds.is_finite() && *seconds >= 0.0 =>
        {
            Ok(SonosCommand::Seek {
                position_seconds: seconds.round() as u64,
            })
        }
        (CapabilityKind::MediaVolume, CapabilityValue::Number(volume))
            if volume.is_finite() && (0.0..=100.0).contains(volume) =>
        {
            Ok(SonosCommand::SetVolume {
                volume: volume.round() as u8,
            })
        }
        (CapabilityKind::MediaMuted, CapabilityValue::Boolean(muted)) => {
            Ok(SonosCommand::SetMute { muted: *muted })
        }
        (CapabilityKind::MediaPlayMode, CapabilityValue::Text(mode)) => {
            Ok(SonosCommand::SetPlayMode {
                mode: SonosPlayMode::parse(mode).ok_or(StatusCode::UNPROCESSABLE_ENTITY)?,
            })
        }
        (CapabilityKind::MediaCrossfade, CapabilityValue::Boolean(enabled)) => {
            Ok(SonosCommand::SetCrossfade { enabled: *enabled })
        }
        (CapabilityKind::AudioBass, CapabilityValue::Number(level)) => Ok(SonosCommand::SetBass {
            level: tone(*level)?,
        }),
        (CapabilityKind::AudioTreble, CapabilityValue::Number(level)) => {
            Ok(SonosCommand::SetTreble {
                level: tone(*level)?,
            })
        }
        (CapabilityKind::AudioLoudness, CapabilityValue::Boolean(enabled)) => {
            Ok(SonosCommand::SetLoudness { enabled: *enabled })
        }
        (CapabilityKind::AudioNightSound, CapabilityValue::Boolean(enabled)) => {
            Ok(SonosCommand::SetNightSound { enabled: *enabled })
        }
        (CapabilityKind::AudioSpeechEnhancement, CapabilityValue::Boolean(enabled)) => {
            Ok(SonosCommand::SetSpeechEnhancement { enabled: *enabled })
        }
        _ => Err(StatusCode::UNPROCESSABLE_ENTITY),
    }
}

fn tone(value: f64) -> Result<i8, StatusCode> {
    (value.is_finite() && (-10.0..=10.0).contains(&value))
        .then(|| value.round() as i8)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_transport_to_coordinator_and_rendering_to_player() {
        assert!(coordinator_command(&CapabilityKind::MediaState));
        assert!(coordinator_command(&CapabilityKind::MediaCrossfade));
        assert!(!coordinator_command(&CapabilityKind::MediaVolume));
        assert!(!coordinator_command(&CapabilityKind::AudioBass));
    }

    #[test]
    fn validates_capability_values_before_protocol_authoring() {
        assert_eq!(
            command(
                &CapabilityKind::MediaState,
                &CapabilityValue::Text("next".into())
            ),
            Ok(SonosCommand::Next)
        );
        assert!(command(&CapabilityKind::AudioBass, &CapabilityValue::Number(11.0)).is_err());
        assert!(
            command(
                &CapabilityKind::MediaSource,
                &CapabilityValue::Text("file:///secret".into())
            )
            .is_err()
        );
    }
}

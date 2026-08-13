use crate::{
    AppState, TtsSynthesis, TtsSynthesisInput,
    device_command::dispatch_capability_command,
    domain::{CapabilityKind, CapabilityValue},
    integrations::google_translate,
};
use axum::http::StatusCode;
use std::time::Duration;
use uuid::Uuid;

pub(crate) async fn generate_speech(
    state: &AppState,
    input: &TtsSynthesisInput,
) -> Result<TtsSynthesis, StatusCode> {
    let config = state.config.load().google_translate.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let language = input.language.as_deref().unwrap_or(&config.language);
    let tld = input.tld.as_deref().unwrap_or(&config.tld);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let bytes = google_translate::synthesize(&client, &input.text, language, tld, input.slow)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Google Translate speech synthesis failed");
            StatusCode::BAD_GATEWAY
        })?;
    let (id, expires_at) = state.google_tts.insert(bytes, config.cache_entries).await;
    let path = format!("/api/media/tts/audio/{id}");
    let audio_url = config
        .public_url
        .map_or(path.clone(), |base| format!("{base}{path}"));
    Ok(TtsSynthesis {
        id,
        audio_url,
        mime_type: "audio/mpeg".into(),
        expires_at,
    })
}

pub(crate) async fn speak_on_device(
    state: &AppState,
    device_id: Uuid,
    message: &str,
    language: Option<String>,
    slow: bool,
) -> Result<(), StatusCode> {
    if state.config.load().google_translate.public_url.is_none() {
        return Err(StatusCode::CONFLICT);
    }
    let (source_capability_id, playback_capability_id) = {
        let home = state.home.read().await;
        let device = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == device_id)
            .ok_or(StatusCode::NOT_FOUND)?;
        speech_capabilities(device).ok_or(StatusCode::UNPROCESSABLE_ENTITY)?
    };
    let speech = generate_speech(
        state,
        &TtsSynthesisInput {
            text: message.into(),
            language,
            tld: None,
            slow,
        },
    )
    .await?;
    dispatch_capability_command(
        state,
        device_id,
        source_capability_id,
        CapabilityValue::Text(speech.audio_url),
        "automation",
    )
    .await?;
    dispatch_capability_command(
        state,
        device_id,
        playback_capability_id,
        CapabilityValue::Text("play".into()),
        "automation",
    )
    .await
    .map(|_| ())
}

fn speech_capabilities(device: &crate::domain::Device) -> Option<(Uuid, Uuid)> {
    let source = device
        .capabilities
        .iter()
        .find(|capability| capability.writable && capability.kind == CapabilityKind::MediaSource)?;
    let playback = device
        .capabilities
        .iter()
        .find(|capability| capability.writable && capability.kind == CapabilityKind::MediaState)?;
    Some((source.id, playback.id))
}

pub(crate) fn is_speech_renderer(device: &crate::domain::Device) -> bool {
    speech_capabilities(device).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Capability, Device, DeviceMetadata};

    fn capability(kind: CapabilityKind, writable: bool) -> Capability {
        Capability {
            id: Uuid::new_v4(),
            kind,
            name: "Media".into(),
            writable,
            unit: None,
            value: CapabilityValue::Text("stopped".into()),
            state_class: None,
            options: vec![],
            constraints: None,
        }
    }

    #[test]
    fn announcements_require_a_writable_source_and_transport() {
        let mut device = Device {
            id: Uuid::new_v4(),
            room_id: Some(Uuid::new_v4()),
            name: "Kitchen speaker".into(),
            available: true,
            capabilities: vec![capability(CapabilityKind::MediaSource, true)],
            metadata: DeviceMetadata::default(),
        };
        assert!(!is_speech_renderer(&device));
        device
            .capabilities
            .push(capability(CapabilityKind::MediaState, true));
        assert!(is_speech_renderer(&device));
    }
}

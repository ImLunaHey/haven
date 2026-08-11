use super::{GoogleCastDevice, client};
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};
use rust_cast::channels::{
    media::{Media, StreamType},
    receiver::CastDeviceApp,
};

pub(super) fn execute(
    device: &GoogleCastDevice,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let cast = client::connect(device)?;
    match kind {
        CapabilityKind::MediaVolume => cast
            .receiver
            .set_volume((number(value)? / 100.0).clamp(0.0, 1.0) as f32)
            .map(|_| ())
            .context("could not set Cast volume"),
        CapabilityKind::MediaMuted => cast
            .receiver
            .set_volume(boolean(value)?)
            .map(|_| ())
            .context("could not set Cast mute"),
        CapabilityKind::MediaState => transport(&cast, text(value)?),
        CapabilityKind::MediaSource => load(&cast, text(value)?),
        _ => anyhow::bail!("unsupported Google Cast capability command"),
    }
}

fn transport(cast: &rust_cast::CastDevice<'_>, command: &str) -> Result<()> {
    let Some(app) = client::active_application(cast)? else {
        anyhow::ensure!(
            matches!(command, "stop" | "stopped" | "idle"),
            "no active Cast media session"
        );
        return Ok(());
    };
    let status = client::media_status(cast, &app)?;
    let Some(entry) = status.entries.first() else {
        anyhow::ensure!(
            matches!(command, "stop" | "stopped" | "idle"),
            "no active Cast media session"
        );
        return Ok(());
    };
    match command.to_ascii_lowercase().as_str() {
        "play" | "playing" | "resume" => cast.media.play(&app.transport_id, entry.media_session_id),
        "pause" | "paused" => cast.media.pause(&app.transport_id, entry.media_session_id),
        "stop" | "stopped" | "idle" => cast.media.stop(&app.transport_id, entry.media_session_id),
        _ => anyhow::bail!("unsupported Cast transport command"),
    }
    .map(|_| ())
    .context("Cast transport command failed")
}

fn load(cast: &rust_cast::CastDevice<'_>, source: &str) -> Result<()> {
    validate_source(source)?;
    let app = match client::active_application(cast)? {
        Some(app) if app.app_id == "CC1AD845" => app,
        _ => cast
            .receiver
            .launch_app(&CastDeviceApp::DefaultMediaReceiver)
            .context("could not launch the default media receiver")?,
    };
    cast.connection
        .connect(app.transport_id.as_str())
        .context("could not open Cast media channel")?;
    let media = Media {
        content_id: source.into(),
        stream_type: StreamType::Buffered,
        content_type: content_type(source).into(),
        metadata: None,
        duration: None,
    };
    cast.media
        .load(app.transport_id.as_str(), app.session_id.as_str(), &media)
        .map(|_| ())
        .context("could not load media on Cast receiver")
}

fn validate_source(value: &str) -> Result<()> {
    anyhow::ensure!(
        value.len() <= 2048
            && reqwest::Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https")),
        "Cast media source must be a bounded HTTP(S) URL"
    );
    Ok(())
}

fn content_type(source: &str) -> &'static str {
    let path = reqwest::Url::parse(source)
        .ok()
        .map(|url| url.path().to_ascii_lowercase())
        .unwrap_or_default();
    if path.ends_with(".mp3") {
        "audio/mpeg"
    } else if path.ends_with(".m4a") {
        "audio/mp4"
    } else if path.ends_with(".flac") {
        "audio/flac"
    } else if path.ends_with(".webm") {
        "video/webm"
    } else if path.ends_with(".m3u8") {
        "application/x-mpegurl"
    } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
        "image/jpeg"
    } else if path.ends_with(".png") {
        "image/png"
    } else {
        "video/mp4"
    }
}

fn text(value: &CapabilityValue) -> Result<&str> {
    match value {
        CapabilityValue::Text(value) => Ok(value),
        _ => anyhow::bail!("expected text value"),
    }
}
fn number(value: &CapabilityValue) -> Result<f64> {
    value
        .number()
        .filter(|value| value.is_finite())
        .ok_or_else(|| anyhow::anyhow!("expected finite number"))
}
fn boolean(value: &CapabilityValue) -> Result<bool> {
    value
        .boolean()
        .ok_or_else(|| anyhow::anyhow!("expected boolean value"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_bounded_web_media_and_infers_common_types() {
        assert!(validate_source("https://media.home/movie.mp4").is_ok());
        assert!(validate_source("file:///private/movie.mp4").is_err());
        assert_eq!(
            content_type("https://media.home/song.flac?token=local"),
            "audio/flac"
        );
        assert_eq!(
            content_type("https://media.home/live.m3u8"),
            "application/x-mpegurl"
        );
    }
}

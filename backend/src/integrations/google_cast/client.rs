use super::{CastSnapshot, GoogleCastDevice};
use anyhow::{Context, Result};
use rust_cast::{
    CastDevice,
    channels::{
        media::{Metadata, PlayerState},
        receiver::Application,
    },
};

const RECEIVER: &str = "receiver-0";

pub(super) fn status(device: &GoogleCastDevice) -> Result<CastSnapshot> {
    let cast = connect(device)?;
    let receiver = cast
        .receiver
        .get_status()
        .context("receiver status failed")?;
    let application = receiver.applications.first().cloned();
    let media = application
        .as_ref()
        .map(|app| media_status(&cast, app))
        .transpose()?;
    let entry = media.as_ref().and_then(|status| status.entries.first());
    let media = entry.and_then(|entry| entry.media.as_ref());
    Ok(CastSnapshot {
        playback: entry
            .map(|entry| playback(entry.player_state))
            .unwrap_or("stop")
            .into(),
        volume_percent: f64::from(receiver.volume.level.unwrap_or_default()) * 100.0,
        muted: receiver.volume.muted.unwrap_or(false),
        source: media.map(|media| media.content_id.clone()),
        position_seconds: entry.and_then(|entry| entry.current_time).map(f64::from),
        duration_seconds: media.and_then(|media| media.duration).map(f64::from),
        application: application.as_ref().map(|app| app.display_name.clone()),
        now_playing: media
            .and_then(|media| media.metadata.as_ref())
            .and_then(title),
    })
}

pub(super) fn connect(device: &GoogleCastDevice) -> Result<CastDevice<'static>> {
    let cast = CastDevice::connect_without_host_verification(device.host.to_string(), device.port)
        .with_context(|| format!("could not connect to {}", device.name))?;
    cast.connection
        .connect(RECEIVER)
        .context("could not open Cast receiver channel")?;
    Ok(cast)
}

pub(super) fn active_application(cast: &CastDevice<'_>) -> Result<Option<Application>> {
    Ok(cast
        .receiver
        .get_status()
        .context("receiver status failed")?
        .applications
        .into_iter()
        .next())
}

pub(super) fn media_status(
    cast: &CastDevice<'_>,
    app: &Application,
) -> Result<rust_cast::channels::media::Status> {
    cast.connection
        .connect(app.transport_id.as_str())
        .context("could not open Cast application channel")?;
    cast.media
        .get_status(app.transport_id.as_str(), None)
        .context("media status failed")
}

fn playback(state: PlayerState) -> &'static str {
    match state {
        PlayerState::Playing | PlayerState::Buffering => "play",
        PlayerState::Paused => "pause",
        PlayerState::Idle => "stop",
    }
}

fn title(metadata: &Metadata) -> Option<String> {
    match metadata {
        Metadata::Generic(value) => value.title.clone().or_else(|| value.subtitle.clone()),
        Metadata::Movie(value) => value.title.clone().or_else(|| value.subtitle.clone()),
        Metadata::TvShow(value) => value
            .episode_title
            .clone()
            .or_else(|| value.series_title.clone()),
        Metadata::MusicTrack(value) => value.title.clone().or_else(|| value.artist.clone()),
        Metadata::Photo(value) => value.title.clone().or_else(|| value.artist.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_cast::channels::media::GenericMediaMetadata;

    #[test]
    fn normalizes_cast_player_states() {
        assert_eq!(playback(PlayerState::Playing), "play");
        assert_eq!(playback(PlayerState::Buffering), "play");
        assert_eq!(playback(PlayerState::Paused), "pause");
        assert_eq!(playback(PlayerState::Idle), "stop");
    }

    #[test]
    fn chooses_human_media_metadata() {
        let metadata = Metadata::Generic(GenericMediaMetadata {
            title: Some("Lounge mix".into()),
            subtitle: Some("Fallback".into()),
            ..GenericMediaMetadata::default()
        });
        assert_eq!(title(&metadata).as_deref(), Some("Lounge mix"));
    }
}

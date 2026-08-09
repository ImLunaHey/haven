use crate::domain::{MediaOverview, MediaPlaybackState, MediaSession};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde_json::Value;

const TICKS_PER_SECOND: u64 = 10_000_000;

pub fn parse_overview(system_payload: &[u8], sessions_payload: &[u8]) -> Result<MediaOverview> {
    let system: Value =
        serde_json::from_slice(system_payload).context("invalid Jellyfin system response")?;
    let sessions: Value =
        serde_json::from_slice(sessions_payload).context("invalid Jellyfin sessions response")?;
    let values = sessions
        .as_array()
        .context("Jellyfin sessions response was not an array")?;
    let mut sessions = values.iter().filter_map(parse_session).collect::<Vec<_>>();
    sessions.sort_by(|left, right| left.device_name.cmp(&right.device_name));
    Ok(MediaOverview {
        status: "connected".into(),
        server_name: string(&system, "ServerName"),
        version: string(&system, "Version"),
        sessions,
        updated_at: Utc::now(),
    })
}

fn parse_session(session: &Value) -> Option<MediaSession> {
    let id = string(session, "Id")?;
    let item = session.get("NowPlayingItem").filter(|item| !item.is_null());
    let paused = session
        .pointer("/PlayState/IsPaused")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let state = if item.is_none() {
        MediaPlaybackState::Stopped
    } else if paused {
        MediaPlaybackState::Paused
    } else {
        MediaPlaybackState::Playing
    };
    Some(MediaSession {
        id,
        user_name: string(session, "UserName"),
        device_name: string(session, "DeviceName").unwrap_or_else(|| "Jellyfin player".into()),
        client: string(session, "Client").unwrap_or_else(|| "Jellyfin".into()),
        state,
        item_id: item.and_then(|item| string(item, "Id")),
        title: item.and_then(|item| string(item, "Name")),
        series_name: item.and_then(|item| string(item, "SeriesName")),
        season_name: item.and_then(|item| string(item, "SeasonName")),
        media_type: item.and_then(|item| string(item, "Type")),
        position_seconds: session
            .pointer("/PlayState/PositionTicks")
            .and_then(Value::as_u64)
            .map(|ticks| ticks / TICKS_PER_SECOND),
        duration_seconds: item
            .and_then(|item| item.get("RunTimeTicks"))
            .and_then(Value::as_u64)
            .map(|ticks| ticks / TICKS_PER_SECOND),
        last_activity: string(session, "LastActivityDate")
            .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
            .map(|value| value.with_timezone(&Utc)),
        supports_remote_control: session
            .get("SupportsRemoteControl")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

fn string(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_playing_paused_and_idle_jellyfin_sessions() {
        let system = br#"{"ServerName":"nova","Version":"10.11.6"}"#;
        let sessions = br#"[
            {"Id":"playing","DeviceName":"Apple TV","Client":"Jellyfin tvOS","UserName":"Luna","SupportsRemoteControl":true,"LastActivityDate":"2026-08-09T10:00:00Z","PlayState":{"IsPaused":false,"PositionTicks":300000000},"NowPlayingItem":{"Id":"movie","Name":"Arrival","Type":"Movie","RunTimeTicks":6000000000}},
            {"Id":"paused","DeviceName":"Web","Client":"Web","PlayState":{"IsPaused":true},"NowPlayingItem":{"Id":"episode","Name":"Episode 1","SeriesName":"Haven","SeasonName":"Season 1","Type":"Episode"}},
            {"Id":"idle","DeviceName":"Phone","Client":"Android","PlayState":{"IsPaused":false}}
        ]"#;
        let overview = parse_overview(system, sessions).expect("valid Jellyfin payloads");
        assert_eq!(overview.server_name.as_deref(), Some("nova"));
        assert_eq!(overview.sessions[0].state, MediaPlaybackState::Playing);
        assert_eq!(overview.sessions[0].position_seconds, Some(30));
        assert_eq!(overview.sessions[1].state, MediaPlaybackState::Stopped);
        assert_eq!(overview.sessions[2].state, MediaPlaybackState::Paused);
        assert_eq!(overview.sessions[2].series_name.as_deref(), Some("Haven"));
    }
}

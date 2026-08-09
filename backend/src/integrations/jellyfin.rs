use crate::domain::{MediaItem, MediaOverview, MediaPlaybackState, MediaSession};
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

pub fn parse_library(payload: &[u8]) -> Result<Vec<MediaItem>> {
    let response: Value =
        serde_json::from_slice(payload).context("invalid Jellyfin library response")?;
    let values = response
        .get("Items")
        .and_then(Value::as_array)
        .context("Jellyfin library response did not contain items")?;
    Ok(values.iter().filter_map(parse_item).collect())
}

fn parse_item(item: &Value) -> Option<MediaItem> {
    Some(MediaItem {
        id: string(item, "Id")?,
        name: string(item, "Name")?,
        media_type: string(item, "Type").unwrap_or_else(|| "Media".into()),
        series_name: string(item, "SeriesName"),
        season_name: string(item, "SeasonName"),
        production_year: item.get("ProductionYear").and_then(Value::as_i64),
        duration_seconds: item
            .get("RunTimeTicks")
            .and_then(Value::as_u64)
            .map(|ticks| ticks / TICKS_PER_SECOND),
        community_rating: item.get("CommunityRating").and_then(Value::as_f64),
        has_image: item
            .get("ImageTags")
            .and_then(|tags| tags.get("Primary"))
            .and_then(Value::as_str)
            .is_some(),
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

    #[test]
    fn parses_bounded_library_items() {
        let payload = br#"{"Items":[
            {"Id":"movie","Name":"Arrival","Type":"Movie","ProductionYear":2016,"RunTimeTicks":69600000000,"CommunityRating":7.9,"ImageTags":{"Primary":"tag"}},
            {"Id":"series","Name":"Severance","Type":"Series"},
            {"Name":"Missing id","Type":"Movie"}
        ],"TotalRecordCount":3}"#;
        let items = parse_library(payload).expect("valid library payload");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "Arrival");
        assert_eq!(items[0].duration_seconds, Some(6960));
        assert!(items[0].has_image);
        assert!(!items[1].has_image);
    }
}

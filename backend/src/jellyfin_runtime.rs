use crate::{
    AppState,
    automation_conditions::conditions_match,
    automation_runtime::dispatch_automation,
    automation_transition_runtime::automation_in_cooldown,
    config::JellyfinConfig,
    domain::{
        AutomationTrigger, MediaItem, MediaOverview, MediaPlaybackState, MediaSession,
        RealtimeEvent,
    },
    integrations::jellyfin,
};
use chrono::Utc;
use std::{
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

pub(crate) async fn jellyfin_adapter(state: AppState) {
    let mut library_refreshed_at: Option<Instant> = None;
    let mut library_config: Option<JellyfinConfig> = None;
    loop {
        let config = state.config.load().jellyfin.clone();
        if library_config.as_ref() != Some(&config) {
            library_refreshed_at = None;
            library_config = Some(config.clone());
        }
        if !config.enabled {
            disable_jellyfin(&state).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
            continue;
        }
        match fetch_overview(&config).await {
            Ok(overview) => {
                apply_overview(&state, overview).await;
                refresh_library_if_due(&state, &config, &mut library_refreshed_at).await;
            }
            Err(error) => mark_jellyfin_error(&state, error).await,
        }
        tokio::time::sleep(Duration::from_secs(config.poll_seconds)).await;
    }
}

async fn disable_jellyfin(state: &AppState) {
    *state.jellyfin_status.write().await = "disabled".into();
    let mut media = state.media.write().await;
    media.status = "disabled".into();
    media.sessions.clear();
    media.updated_at = Utc::now();
    state.media_library.write().await.clear();
    state.jellyfin_initialized.store(false, Ordering::Release);
}

async fn apply_overview(state: &AppState, overview: MediaOverview) {
    let previous = state.media.read().await.clone();
    let initialized = state.jellyfin_initialized.swap(true, Ordering::AcqRel);
    let changed = previous.status != overview.status
        || previous.server_name != overview.server_name
        || previous.version != overview.version
        || previous.sessions != overview.sessions;
    *state.media.write().await = overview.clone();
    *state.jellyfin_status.write().await = "connected".into();
    if changed {
        let _ = state.tx.send(RealtimeEvent::MediaChanged);
    }
    if initialized {
        evaluate_media_changes(state, &previous.sessions, &overview.sessions).await;
    }
}

async fn refresh_library_if_due(
    state: &AppState,
    config: &JellyfinConfig,
    refreshed_at: &mut Option<Instant>,
) {
    if refreshed_at.is_some_and(|refreshed| refreshed.elapsed().as_secs() < 300) {
        return;
    }
    match fetch_library(config).await {
        Ok(library) => {
            let changed = *state.media_library.read().await != library;
            *state.media_library.write().await = library;
            *refreshed_at = Some(Instant::now());
            if changed {
                let _ = state.tx.send(RealtimeEvent::MediaChanged);
            }
        }
        Err(error) => tracing::warn!(%error, "Jellyfin library refresh failed"),
    }
}

async fn mark_jellyfin_error(state: &AppState, error: anyhow::Error) {
    *state.jellyfin_status.write().await = "error".into();
    let mut media = state.media.write().await;
    media.status = "error".into();
    media.updated_at = Utc::now();
    tracing::warn!(%error, "Jellyfin polling failed");
}

async fn fetch_library(config: &JellyfinConfig) -> anyhow::Result<Vec<MediaItem>> {
    let base = config.base_url.trim_end_matches('/');
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?
        .get(format!("{base}/Items"))
        .header("X-Emby-Token", config.api_key.trim())
        .query(&[
            ("Recursive", "true"),
            ("IncludeItemTypes", "Movie,Series,Episode,Audio,MusicAlbum"),
            (
                "Fields",
                "PrimaryImageAspectRatio,RunTimeTicks,ProductionYear,CommunityRating,SeriesName,SeasonName",
            ),
            ("SortBy", "DateCreated"),
            ("SortOrder", "Descending"),
            ("Limit", "60"),
        ])
        .send()
        .await?;
    anyhow::ensure!(
        response.status().is_success(),
        "Jellyfin rejected the library request"
    );
    jellyfin::parse_library(&response.bytes().await?)
}

pub(crate) async fn fetch_overview(config: &JellyfinConfig) -> anyhow::Result<MediaOverview> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()?;
    let base = config.base_url.trim_end_matches('/');
    let system = client
        .get(format!("{base}/System/Info"))
        .header("X-Emby-Token", config.api_key.trim())
        .send()
        .await?;
    anyhow::ensure!(
        system.status().is_success(),
        "Jellyfin rejected the system request"
    );
    let sessions = client
        .get(format!("{base}/Sessions"))
        .header("X-Emby-Token", config.api_key.trim())
        .send()
        .await?;
    anyhow::ensure!(
        sessions.status().is_success(),
        "Jellyfin rejected the sessions request"
    );
    jellyfin::parse_overview(&system.bytes().await?, &sessions.bytes().await?)
}

async fn evaluate_media_changes(
    state: &AppState,
    previous: &[MediaSession],
    current: &[MediaSession],
) {
    for session in current {
        let previous_state = previous
            .iter()
            .find(|candidate| candidate.id == session.id)
            .map(|candidate| &candidate.state)
            .unwrap_or(&MediaPlaybackState::Stopped);
        if previous_state != &session.state {
            evaluate_media_transition(state, session, previous_state).await;
        }
    }
    for session in previous.iter().filter(|session| {
        session.state != MediaPlaybackState::Stopped
            && !current.iter().any(|candidate| candidate.id == session.id)
    }) {
        let mut stopped = session.clone();
        stopped.state = MediaPlaybackState::Stopped;
        evaluate_media_transition(state, &stopped, &session.state).await;
    }
}

async fn evaluate_media_transition(
    state: &AppState,
    session: &MediaSession,
    previous: &MediaPlaybackState,
) {
    let automations = state.automations.read().await.clone();
    for automation in automations.into_iter().filter(|automation| {
        media_trigger_matches(&automation.trigger, automation.enabled, session, previous)
    }) {
        if automation_in_cooldown(&automation, Utc::now())
            || !conditions_match(state, &automation.conditions).await
        {
            continue;
        }
        if let Some(stored) = state
            .automations
            .write()
            .await
            .iter_mut()
            .find(|stored| stored.id == automation.id)
        {
            stored.last_run = Some(Utc::now());
        }
        let state = state.clone();
        let reason = media_reason(session, previous);
        tokio::spawn(async move {
            dispatch_automation(&state, &automation, "media_playback", &reason).await;
        });
    }
}

fn media_reason(session: &MediaSession, previous: &MediaPlaybackState) -> String {
    match session.title.as_deref() {
        Some(title) => format!(
            "{} changed from {previous:?} to {:?} while playing {title}.",
            session.device_name, session.state
        ),
        None => format!(
            "{} changed from {previous:?} to {:?}.",
            session.device_name, session.state
        ),
    }
}

fn media_trigger_matches(
    trigger: &AutomationTrigger,
    enabled: bool,
    session: &MediaSession,
    previous: &MediaPlaybackState,
) -> bool {
    enabled
        && previous != &session.state
        && matches!(
            trigger,
            AutomationTrigger::MediaPlayback { device_name, state }
                if state == &session.state
                    && device_name.as_deref().is_none_or(|expected| {
                        expected.eq_ignore_ascii_case(&session.device_name)
                    })
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_trigger_only_matches_real_state_edges() {
        let session = MediaSession {
            id: "session".into(),
            user_name: Some("Luna".into()),
            device_name: "Apple TV".into(),
            client: "Jellyfin tvOS".into(),
            state: MediaPlaybackState::Playing,
            item_id: Some("movie".into()),
            title: Some("Arrival".into()),
            series_name: None,
            season_name: None,
            media_type: Some("Movie".into()),
            position_seconds: Some(30),
            duration_seconds: Some(600),
            last_activity: Some(Utc::now()),
            supports_remote_control: true,
        };
        let trigger = AutomationTrigger::MediaPlayback {
            device_name: Some("apple tv".into()),
            state: MediaPlaybackState::Playing,
        };

        assert!(media_trigger_matches(
            &trigger,
            true,
            &session,
            &MediaPlaybackState::Stopped,
        ));
        assert!(!media_trigger_matches(
            &trigger,
            true,
            &session,
            &MediaPlaybackState::Playing,
        ));
        assert!(!media_trigger_matches(
            &trigger,
            false,
            &session,
            &MediaPlaybackState::Stopped,
        ));
    }
}

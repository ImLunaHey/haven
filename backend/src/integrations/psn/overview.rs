use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

use super::{AccountSnapshot, Presence, observations::normalise_platform};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct PsnLatestTrophy {
    pub name: String,
    pub detail: Option<String>,
    pub icon_url: Option<String>,
    pub trophy_type: String,
    pub earned_rate: Option<String>,
    pub earned_at: String,
    pub game_name: String,
    pub game_icon_url: Option<String>,
    pub platform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PsnOverview {
    pub available: bool,
    pub online_id: String,
    pub online: bool,
    pub current_game: Option<String>,
    pub active_platform: Option<String>,
    pub playstation_plus: bool,
    pub registered_console_count: usize,
    #[ts(type = "number | null")]
    pub trophy_level: Option<u64>,
    pub trophy_progress: u32,
    #[ts(type = "number")]
    pub bronze_trophies: u64,
    #[ts(type = "number")]
    pub silver_trophies: u64,
    #[ts(type = "number")]
    pub gold_trophies: u64,
    #[ts(type = "number")]
    pub platinum_trophies: u64,
    pub latest_trophy: Option<PsnLatestTrophy>,
    pub last_online: Option<String>,
    pub updated_at: DateTime<Utc>,
}

pub(super) fn from_snapshot(account: &AccountSnapshot, presence: &Presence) -> PsnOverview {
    let primary = presence.primary_platform_info.as_ref();
    let online = primary.is_some_and(|value| value.online_status == "online");
    let current_game = online
        .then(|| presence.game_title_info_list.first())
        .flatten()
        .map(|title| title.title_name.clone());
    let active_platform = primary
        .map(|value| normalise_platform(&value.platform))
        .filter(|platform| !platform.is_empty());

    PsnOverview {
        available: true,
        online_id: account.profile.online_id.clone(),
        online,
        current_game,
        active_platform,
        playstation_plus: account.profile.is_plus,
        registered_console_count: account
            .devices
            .iter()
            .map(|device| device.device_id.trim())
            .filter(|device_id| !device_id.is_empty())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        trophy_level: account.trophies.trophy_level,
        trophy_progress: account.trophies.progress,
        bronze_trophies: account.trophies.earned_trophies.bronze,
        silver_trophies: account.trophies.earned_trophies.silver,
        gold_trophies: account.trophies.earned_trophies.gold,
        platinum_trophies: account.trophies.earned_trophies.platinum,
        latest_trophy: account
            .latest_trophy
            .as_ref()
            .map(|trophy| PsnLatestTrophy {
                name: trophy.name.clone(),
                detail: trophy.detail.clone(),
                icon_url: trophy.icon_url.clone(),
                trophy_type: trophy.trophy_type.clone(),
                earned_rate: trophy.earned_rate.clone(),
                earned_at: trophy.earned_at.clone(),
                game_name: trophy.game_name.clone(),
                game_icon_url: trophy.game_icon_url.clone(),
                platform: trophy.platform.clone(),
            }),
        last_online: primary.and_then(|value| value.last_online_date.clone()),
        updated_at: Utc::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::psn::LatestTrophy;
    use crate::integrations::psn::models::{
        AccountDevice, GameTitle, PlatformPresence, Profile, TrophyCounts, TrophySummary,
    };

    fn account() -> AccountSnapshot {
        AccountSnapshot {
            account_id: "12345".into(),
            devices: vec![
                AccountDevice {
                    device_id: "one-console".into(),
                    device_type: "PS5".into(),
                    activation_type: "PRIMARY".into(),
                    activation_date: None,
                },
                AccountDevice {
                    device_id: "one-console".into(),
                    device_type: "PS5".into(),
                    activation_type: "PSN_GAME_V3".into(),
                    activation_date: None,
                },
            ],
            profile: Profile {
                online_id: "HavenPlayer".into(),
                is_plus: true,
            },
            trophies: TrophySummary {
                trophy_level: Some(123),
                progress: 42,
                earned_trophies: TrophyCounts {
                    bronze: 10,
                    silver: 4,
                    gold: 2,
                    platinum: 1,
                },
            },
            latest_trophy: Some(LatestTrophy {
                name: "A Great Height".into(),
                detail: Some("Reached the summit.".into()),
                icon_url: Some("https://example.test/trophy.png".into()),
                trophy_type: "gold".into(),
                earned_rate: Some("12.5".into()),
                earned_at: "2026-08-12T11:00:00Z".into(),
                game_name: "Astro's Playroom".into(),
                game_icon_url: Some("https://example.test/game.png".into()),
                platform: "PS5".into(),
            }),
        }
    }

    #[test]
    fn exposes_account_activity_without_turning_registrations_into_rooms() {
        let overview = from_snapshot(
            &account(),
            &Presence {
                primary_platform_info: Some(PlatformPresence {
                    online_status: "online".into(),
                    platform: "ps5".into(),
                    last_online_date: Some("2026-08-12T12:00:00Z".into()),
                }),
                game_title_info_list: vec![GameTitle {
                    title_name: "Astro's Playroom".into(),
                    launch_platform: "PS5".into(),
                }],
                ..Presence::default()
            },
        );

        assert!(overview.available);
        assert!(overview.online);
        assert_eq!(overview.current_game.as_deref(), Some("Astro's Playroom"));
        assert_eq!(overview.active_platform.as_deref(), Some("PS5"));
        assert_eq!(overview.registered_console_count, 1);
        assert_eq!(overview.trophy_level, Some(123));
        assert_eq!(
            overview.latest_trophy.as_ref().unwrap().name,
            "A Great Height"
        );
    }

    #[test]
    fn offline_or_unknown_values_stay_absent_instead_of_becoming_zeroes() {
        let mut account = account();
        account.trophies.trophy_level = None;
        account.latest_trophy = None;
        let overview = from_snapshot(&account, &Presence::default());

        assert!(!overview.online);
        assert_eq!(overview.current_game, None);
        assert_eq!(overview.active_platform, None);
        assert_eq!(overview.last_online, None);
        assert_eq!(overview.trophy_level, None);
        assert_eq!(overview.latest_trophy, None);
    }
}

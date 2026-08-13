use chrono::DateTime;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatestTrophy {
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TrophyTitlesResponse {
    #[serde(default)]
    pub trophy_titles: Vec<TrophyTitle>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TrophyTitle {
    pub np_service_name: String,
    pub np_communication_id: String,
    pub trophy_title_name: String,
    #[serde(default)]
    pub trophy_title_icon_url: Option<String>,
    #[serde(default)]
    pub trophy_title_platform: String,
    #[serde(default)]
    earned_trophies: TrophyCounts,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct TrophyCounts {
    #[serde(default)]
    bronze: u32,
    #[serde(default)]
    silver: u32,
    #[serde(default)]
    gold: u32,
    #[serde(default)]
    platinum: u32,
}

impl TrophyCounts {
    fn any(&self) -> bool {
        self.bronze > 0 || self.silver > 0 || self.gold > 0 || self.platinum > 0
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TrophyListResponse {
    #[serde(default)]
    pub trophies: Vec<Trophy>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Trophy {
    pub trophy_id: u32,
    #[serde(default)]
    pub earned: bool,
    #[serde(default)]
    pub earned_date_time: Option<String>,
    #[serde(default)]
    pub trophy_type: String,
    #[serde(default)]
    pub trophy_earned_rate: Option<String>,
    #[serde(default)]
    pub trophy_name: Option<String>,
    #[serde(default)]
    pub trophy_detail: Option<String>,
    #[serde(default)]
    pub trophy_icon_url: Option<String>,
}

pub(super) fn resolve(
    title: &TrophyTitle,
    earned: &TrophyListResponse,
    definitions: &TrophyListResponse,
) -> Option<LatestTrophy> {
    let latest = earned
        .trophies
        .iter()
        .filter(|trophy| trophy.earned)
        .filter_map(|trophy| {
            let earned_at = trophy.earned_date_time.as_deref()?;
            let parsed = DateTime::parse_from_rfc3339(earned_at).ok()?;
            Some((trophy, parsed))
        })
        .max_by_key(|(_, earned_at)| *earned_at)?
        .0;
    let definition = definitions
        .trophies
        .iter()
        .find(|trophy| trophy.trophy_id == latest.trophy_id)?;
    let name = definition.trophy_name.as_deref()?.trim();
    if name.is_empty() {
        return None;
    }

    Some(LatestTrophy {
        name: name.into(),
        detail: non_empty(definition.trophy_detail.as_deref()),
        icon_url: non_empty(definition.trophy_icon_url.as_deref()),
        trophy_type: latest.trophy_type.clone(),
        earned_rate: non_empty(latest.trophy_earned_rate.as_deref()),
        earned_at: latest
            .earned_date_time
            .clone()
            .expect("validated timestamp"),
        game_name: title.trophy_title_name.clone(),
        game_icon_url: title.trophy_title_icon_url.clone(),
        platform: title.trophy_title_platform.clone(),
    })
}

pub(super) fn latest_earned_title(response: &TrophyTitlesResponse) -> Option<&TrophyTitle> {
    response
        .trophy_titles
        .iter()
        .find(|title| title.earned_trophies.any())
}

fn non_empty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title() -> TrophyTitle {
        TrophyTitle {
            np_service_name: "trophy2".into(),
            np_communication_id: "NPWR00001_00".into(),
            trophy_title_name: "Astro Bot".into(),
            trophy_title_icon_url: Some("https://example.test/game.png".into()),
            trophy_title_platform: "PS5".into(),
            earned_trophies: TrophyCounts {
                bronze: 1,
                ..TrophyCounts::default()
            },
        }
    }

    fn trophy(id: u32, earned_at: Option<&str>) -> Trophy {
        Trophy {
            trophy_id: id,
            earned: earned_at.is_some(),
            earned_date_time: earned_at.map(Into::into),
            trophy_type: "gold".into(),
            trophy_earned_rate: Some("12.5".into()),
            trophy_name: None,
            trophy_detail: None,
            trophy_icon_url: None,
        }
    }

    #[test]
    fn resolves_the_newest_earned_trophy_by_timestamp_not_response_order() {
        let earned = TrophyListResponse {
            trophies: vec![
                trophy(7, Some("2026-08-10T12:00:00Z")),
                trophy(3, Some("2026-08-12T21:30:00Z")),
                trophy(9, None),
            ],
        };
        let mut definition = trophy(3, None);
        definition.trophy_name = Some("A Great Height".into());
        definition.trophy_detail = Some("Reached the summit.".into());
        definition.trophy_icon_url = Some("https://example.test/trophy.png".into());

        let latest = resolve(
            &title(),
            &earned,
            &TrophyListResponse {
                trophies: vec![definition],
            },
        )
        .unwrap();

        assert_eq!(latest.name, "A Great Height");
        assert_eq!(latest.game_name, "Astro Bot");
        assert_eq!(latest.trophy_type, "gold");
        assert_eq!(latest.earned_at, "2026-08-12T21:30:00Z");
    }

    #[test]
    fn malformed_or_absent_earned_dates_do_not_become_recent_activity() {
        let earned = TrophyListResponse {
            trophies: vec![trophy(1, None), trophy(2, Some("not-a-date"))],
        };
        assert!(resolve(&title(), &earned, &TrophyListResponse { trophies: vec![] }).is_none());
    }

    #[test]
    fn skips_recently_synced_titles_that_have_not_earned_a_trophy() {
        let mut unearned = title();
        unearned.trophy_title_name = "Newly synced game".into();
        unearned.earned_trophies = TrophyCounts::default();
        let earned = title();
        let response = TrophyTitlesResponse {
            trophy_titles: vec![unearned, earned],
        };

        assert_eq!(
            latest_earned_title(&response).unwrap().trophy_title_name,
            "Astro Bot"
        );
    }
}

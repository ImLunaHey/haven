use serde::{Deserialize, Deserializer};

use super::LatestTrophy;

#[derive(Debug, Clone)]
pub struct AccountSnapshot {
    pub account_id: String,
    pub devices: Vec<AccountDevice>,
    pub profile: Profile,
    pub trophies: TrophySummary,
    pub latest_trophy: Option<LatestTrophy>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDevicesResponse {
    pub account_id: String,
    #[serde(default)]
    pub account_devices: Vec<AccountDevice>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDevice {
    pub device_id: String,
    pub device_type: String,
    #[serde(default)]
    pub activation_type: String,
    #[serde(default)]
    pub activation_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub online_id: String,
    #[serde(default)]
    pub is_plus: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresenceResponse {
    pub basic_presence: Presence,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Presence {
    #[serde(default)]
    pub availability: String,
    #[serde(default)]
    pub primary_platform_info: Option<PlatformPresence>,
    #[serde(default)]
    pub game_title_info_list: Vec<GameTitle>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformPresence {
    pub online_status: String,
    pub platform: String,
    #[serde(default)]
    pub last_online_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameTitle {
    pub title_name: String,
    #[serde(default)]
    pub launch_platform: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrophySummary {
    #[serde(default, deserialize_with = "optional_u64_from_string_or_number")]
    pub trophy_level: Option<u64>,
    pub progress: u32,
    pub earned_trophies: TrophyCounts,
}

fn optional_u64_from_string_or_number<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value {
        serde_json::Value::Number(value) => value.as_u64(),
        serde_json::Value::String(value) => value.parse().ok(),
        _ => None,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct TrophyCounts {
    pub bronze: u64,
    pub silver: u64,
    pub gold: u64,
    pub platinum: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_current_presence_without_fabricating_optional_fields() {
        let response: PresenceResponse = serde_json::from_value(serde_json::json!({
            "basicPresence": {
                "availability": "availableToPlay",
                "primaryPlatformInfo": {
                    "onlineStatus": "online",
                    "platform": "PS5",
                    "lastOnlineDate": "2026-08-12T12:00:00Z"
                },
                "gameTitleInfoList": [{
                    "npTitleId": "PPSA00001_00",
                    "titleName": "Astro's Playroom",
                    "format": "PS5",
                    "launchPlatform": "PS5"
                }]
            }
        }))
        .unwrap();
        assert_eq!(
            response.basic_presence.game_title_info_list[0].title_name,
            "Astro's Playroom"
        );
        assert_eq!(
            response
                .basic_presence
                .primary_platform_info
                .unwrap()
                .platform,
            "PS5"
        );
    }

    #[test]
    fn decodes_registered_devices_and_trophy_counts() {
        let devices: AccountDevicesResponse = serde_json::from_value(serde_json::json!({
            "accountId": "12345",
            "accountDevices": [{"deviceId":"console", "deviceType":"PS5", "activationType":"PRIMARY", "activationDate":"2026-01-01T00:00:00Z", "accountDeviceVector":"v"}]
        })).unwrap();
        let trophies: TrophySummary = serde_json::from_value(serde_json::json!({
            "accountId": "12345", "trophyLevel":123, "progress":42,
            "tier":2, "earnedTrophies":{"bronze":10,"silver":4,"gold":2,"platinum":1}
        }))
        .unwrap();
        assert_eq!(devices.account_id, "12345");
        assert_eq!(devices.account_devices[0].device_id, "console");
        assert_eq!(devices.account_devices[0].device_type, "PS5");
        assert_eq!(devices.account_devices[0].activation_type, "PRIMARY");
        assert_eq!(trophies.trophy_level, Some(123));
        assert_eq!(trophies.earned_trophies.platinum, 1);
    }

    #[test]
    fn trophy_level_accepts_legacy_strings_without_inventing_unknown_values() {
        let legacy: TrophySummary = serde_json::from_value(serde_json::json!({
            "trophyLevel":"403", "progress":42,
            "earnedTrophies":{"bronze":10,"silver":4,"gold":2,"platinum":1}
        }))
        .unwrap();
        let unknown: TrophySummary = serde_json::from_value(serde_json::json!({
            "trophyLevel":"unknown", "progress":42,
            "earnedTrophies":{"bronze":10,"silver":4,"gold":2,"platinum":1}
        }))
        .unwrap();
        assert_eq!(legacy.trophy_level, Some(403));
        assert_eq!(unknown.trophy_level, None);
    }
}

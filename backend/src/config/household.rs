use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct HouseholdConfig {
    pub away_grace_seconds: i64,
    pub network_presence_grace_seconds: i64,
    pub quiet_hours_start: u32,
    pub quiet_hours_end: u32,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub members: Vec<HouseholdMemberConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct HouseholdMemberConfig {
    pub id: String,
    pub name: String,
    pub network_client_ids: Vec<String>,
}

impl Default for HouseholdConfig {
    fn default() -> Self {
        Self {
            away_grace_seconds: 900,
            network_presence_grace_seconds: 300,
            quiet_hours_start: 22,
            quiet_hours_end: 6,
            latitude: None,
            longitude: None,
            members: Vec::new(),
        }
    }
}

pub(super) fn validate(config: &HouseholdConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        config.away_grace_seconds >= 5,
        "{}: household.away_grace_seconds must be at least 5",
        path.display()
    );
    anyhow::ensure!(
        (30..=86_400).contains(&config.network_presence_grace_seconds),
        "{}: household.network_presence_grace_seconds must be between 30 and 86400",
        path.display()
    );
    anyhow::ensure!(
        config.quiet_hours_start < 24 && config.quiet_hours_end < 24,
        "{}: quiet hours must be between 0 and 23",
        path.display()
    );
    validate_coordinates(config, path)?;
    validate_members(&config.members, path)
}

fn validate_coordinates(config: &HouseholdConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        config.latitude.is_some() == config.longitude.is_some(),
        "{}: household latitude and longitude must be configured together",
        path.display()
    );
    if let (Some(latitude), Some(longitude)) = (config.latitude, config.longitude) {
        anyhow::ensure!(
            (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude),
            "{}: household coordinates are outside valid bounds",
            path.display()
        );
    }
    Ok(())
}

fn validate_members(members: &[HouseholdMemberConfig], path: &Path) -> Result<()> {
    let mut member_ids = HashSet::new();
    let mut network_client_ids = HashSet::new();
    for member in members {
        anyhow::ensure!(
            safe_member_id(&member.id) && member_ids.insert(member.id.to_ascii_lowercase()),
            "{}: household member IDs must be unique and contain only letters, numbers, hyphens, or underscores",
            path.display()
        );
        anyhow::ensure!(
            !member.name.trim().is_empty(),
            "{}: household members require a name",
            path.display()
        );
        anyhow::ensure!(
            !member.network_client_ids.is_empty()
                && member
                    .network_client_ids
                    .iter()
                    .all(|id| !id.trim().is_empty()),
            "{}: household members require at least one network client ID",
            path.display()
        );
        for client_id in &member.network_client_ids {
            anyhow::ensure!(
                network_client_ids.insert(client_id.to_ascii_lowercase()),
                "{}: network client IDs can only belong to one household member",
                path.display()
            );
        }
    }
    Ok(())
}

fn safe_member_id(value: &str) -> bool {
    !value.trim().is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn members_require_stable_unique_network_identity() {
        let configured: Config = toml::from_str(
            r#"[household]
network_presence_grace_seconds = 600

[[household.members]]
id = "luna"
name = "Luna"
network_client_ids = ["client:phone"]"#,
        )
        .expect("valid household member config");
        assert_eq!(configured.household.members[0].name, "Luna");
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let duplicate: Config = toml::from_str(
            r#"[[household.members]]
id = "luna"
name = "Luna"
network_client_ids = ["client:phone"]

[[household.members]]
id = "guest"
name = "Guest"
network_client_ids = ["CLIENT:PHONE"]"#,
        )
        .expect("valid TOML shape");
        assert!(duplicate.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn solar_coordinates_must_be_complete_and_bounded() {
        let incomplete: Config =
            toml::from_str("[household]\nlatitude = 51.5").expect("valid TOML shape");
        assert!(incomplete.validate(Path::new("test.toml")).is_err());
        let complete: Config =
            toml::from_str("[household]\nlatitude = 51.5074\nlongitude = -0.1278")
                .expect("valid coordinates");
        assert!(complete.validate(Path::new("test.toml")).is_ok());
    }
}

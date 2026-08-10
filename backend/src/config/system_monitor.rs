use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct SystemMonitorConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub name: String,
    pub disk_path: String,
}

impl Default for SystemMonitorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            name: "Haven host".into(),
            disk_path: "/".into(),
        }
    }
}

pub(super) fn validate(config: &SystemMonitorConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds)
            && !config.name.trim().is_empty()
            && config.name.len() <= 100
            && !config.disk_path.trim().is_empty(),
        "{}: system_monitor requires a name, disk path, and poll interval between 5 and 3600 seconds",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn requires_identity_disk_path_and_bounded_polling() {
        let valid: Config = toml::from_str(
            r#"[system_monitor]
enabled = true
name = "Haven host"
disk_path = "/""#,
        )
        .expect("valid system monitor config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let invalid: Config =
            toml::from_str("[system_monitor]\nname = ''\ndisk_path = ''\npoll_seconds = 4")
                .expect("valid TOML shape");
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }
}

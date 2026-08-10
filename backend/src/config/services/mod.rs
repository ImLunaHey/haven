mod kind;

pub use kind::ServiceKind;

use crate::integration_recipes::{self, DeliveryKind};
use anyhow::{Context, Result};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ServiceMonitorConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub targets: Vec<ServiceTargetConfig>,
    pub recipe_targets: Vec<RecipeTargetConfig>,
}

impl Default for ServiceMonitorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 60,
            targets: Vec::new(),
            recipe_targets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct RecipeTargetConfig {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub base_url: String,
    pub token: String,
    pub username: String,
    pub password: String,
    pub webhook_secret: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct ServiceTargetConfig {
    pub id: String,
    pub name: String,
    pub kind: ServiceKind,
    pub base_url: String,
    pub token: String,
    pub username: String,
    pub password: String,
}

impl Default for ServiceTargetConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: ServiceKind::Nextcloud,
            base_url: String::new(),
            token: String::new(),
            username: String::new(),
            password: String::new(),
        }
    }
}

pub(super) fn validate(config: &ServiceMonitorConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (10..=86_400).contains(&config.poll_seconds),
        "{}: services.poll_seconds must be between 10 and 86400",
        path.display()
    );
    let mut ids = HashSet::new();
    for target in &config.targets {
        validate_native_target(target, config.enabled, &mut ids, path)?;
    }
    integration_recipes::validate_catalogue().with_context(|| {
        format!(
            "{}: compiled integration recipe catalogue is invalid",
            path.display()
        )
    })?;
    for target in &config.recipe_targets {
        validate_recipe_target(target, &mut ids, path)?;
    }
    Ok(())
}

fn validate_native_target(
    target: &ServiceTargetConfig,
    enabled: bool,
    ids: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    anyhow::ensure!(
        safe_id(&target.id)
            && ids.insert(target.id.to_ascii_lowercase())
            && !target.name.trim().is_empty()
            && target.name.len() <= 100
            && target.base_url.len() <= 2_048
            && target.token.len() <= 2_048
            && target.username.len() <= 256
            && target.password.len() <= 2_048
            && credential_free_http_url(&target.base_url),
        "{}: service targets require unique safe IDs, names and credential-free HTTP(S) URLs",
        path.display()
    );
    if enabled {
        anyhow::ensure!(
            target
                .kind
                .credentials_valid(&target.token, &target.username, &target.password),
            "{}: enabled {:?} service '{}' is missing required credentials",
            path.display(),
            target.kind,
            target.id
        );
    }
    Ok(())
}

fn validate_recipe_target(
    target: &RecipeTargetConfig,
    ids: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    let recipe = integration_recipes::find(target.domain.trim());
    let delivery_valid = recipe.is_some_and(|recipe| match recipe.delivery {
        DeliveryKind::Poll => credential_free_http_url(&target.base_url),
        DeliveryKind::Webhook => {
            target.base_url.trim().is_empty() && (16..=512).contains(&target.webhook_secret.len())
        }
    });
    anyhow::ensure!(
        safe_id(&target.id)
            && ids.insert(target.id.to_ascii_lowercase())
            && !target.name.trim().is_empty()
            && target.name.len() <= 100
            && target.domain.len() <= 100
            && target.base_url.len() <= 2_048
            && target.token.len() <= 2_048
            && target.username.len() <= 256
            && target.password.len() <= 2_048
            && target.webhook_secret.len() <= 512
            && delivery_valid
            && recipe.is_some_and(|recipe| {
                recipe
                    .auth
                    .credentials_present(&target.token, &target.username, &target.password)
            }),
        "{}: recipe targets require a known domain, unique safe ID, name, valid delivery configuration and the recipe's credentials",
        path.display()
    );
    Ok(())
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_-".contains(character))
}

fn credential_free_http_url(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.username().is_empty()
            && url.password().is_none()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn native_and_recipe_targets_are_hot_reloadable_and_validated() {
        let configured: Config = toml::from_str(
            r#"[services]
enabled = true
poll_seconds = 30

[[services.targets]]
id = "sonarr"
name = "Sonarr"
kind = "sonarr"
base_url = "http://10.0.0.20:8989"
token = "api-key"

[[services.targets]]
id = "nextcloud"
name = "Nextcloud"
kind = "nextcloud"
base_url = "https://cloud.example.test""#,
        )
        .expect("valid service config");
        assert_eq!(configured.services.targets.len(), 2);
        assert!(configured.validate(Path::new("test.toml")).is_ok());

        let missing_token: Config = toml::from_str(
            r#"[services]
enabled = true

[[services.targets]]
id = "sonarr"
name = "Sonarr"
kind = "sonarr"
base_url = "http://10.0.0.20:8989""#,
        )
        .expect("valid TOML shape");
        assert!(missing_token.validate(Path::new("test.toml")).is_err());

        let recipe: Config = toml::from_str(
            r#"[[services.recipe_targets]]
id = "transmission"
name = "Transmission"
domain = "transmission"
base_url = "http://10.0.0.20:9091"
username = "haven"
password = "secret""#,
        )
        .expect("valid recipe service config");
        assert!(recipe.validate(Path::new("test.toml")).is_ok());

        let missing_webhook_secret: Config = toml::from_str(
            r#"[[services.recipe_targets]]
id = "abode"
name = "Abode"
domain = "abode""#,
        )
        .expect("valid TOML shape");
        assert!(
            missing_webhook_secret
                .validate(Path::new("test.toml"))
                .is_err()
        );
    }
}

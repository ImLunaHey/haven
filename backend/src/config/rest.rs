use crate::domain::CapabilityKind;
use anyhow::{Context, Result};
use reqwest::{
    Url,
    header::{HeaderName, HeaderValue},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct RestConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub resources: Vec<RestResourceConfig>,
}

impl Default for RestConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            timeout_seconds: 10,
            resources: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct RestResourceConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    pub username: String,
    pub password: String,
    pub bearer_token: String,
    pub headers: HashMap<String, String>,
    pub verify_tls: bool,
    pub capabilities: Vec<RestCapabilityConfig>,
}

impl Default for RestResourceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            url: String::new(),
            username: String::new(),
            password: String::new(),
            bearer_token: String::new(),
            headers: HashMap::new(),
            verify_tls: true,
            capabilities: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RestCapabilityConfig {
    pub kind: CapabilityKind,
    pub json_pointer: String,
    pub value_type: RestValueType,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub command: Option<RestCommandConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RestValueType {
    Number,
    Boolean,
    Text,
    TextList,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RestCommandConfig {
    pub url: String,
    pub method: String,
    #[serde(default)]
    pub value_field: Option<String>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
}

pub(super) fn validate(config: &RestConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds) && (1..=60).contains(&config.timeout_seconds),
        "{}: rest poll_seconds must be 5..3600 and timeout_seconds must be 1..60",
        path.display()
    );
    let mut resource_ids = HashSet::new();
    for resource in &config.resources {
        validate_resource(resource, &mut resource_ids, path)?;
    }
    Ok(())
}

fn validate_resource(
    resource: &RestResourceConfig,
    resource_ids: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    let id_valid = !resource.id.is_empty()
        && resource.id.len() <= 80
        && resource
            .id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'));
    anyhow::ensure!(
        id_valid
            && resource_ids.insert(resource.id.to_ascii_lowercase())
            && !resource.name.trim().is_empty()
            && resource.name.len() <= 100
            && is_http_url(&resource.url)
            && resource.username.is_empty() == resource.password.is_empty()
            && (resource.bearer_token.is_empty() || resource.username.is_empty())
            && valid_headers(&resource.headers)
            && !resource.capabilities.is_empty()
            && resource.capabilities.len() <= 128,
        "{}: REST resources require a unique safe id, name, HTTP(S) URL, one authentication method, safe headers and capabilities",
        path.display()
    );
    let mut kinds = HashSet::new();
    for capability in &resource.capabilities {
        validate_capability(capability, &mut kinds, path)?;
    }
    Ok(())
}

fn validate_capability(
    capability: &RestCapabilityConfig,
    kinds: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    let kind = serde_json::to_string(&capability.kind)
        .context("could not validate REST capability kind")?;
    let command_valid = capability.command.as_ref().is_none_or(|command| {
        matches!(
            command.method.to_ascii_uppercase().as_str(),
            "POST" | "PUT" | "PATCH"
        ) && is_http_url(&command.url)
            && command
                .value_field
                .as_ref()
                .is_none_or(|field| !field.trim().is_empty() && field.len() <= 100)
            && valid_headers(&command.headers)
    });
    anyhow::ensure!(
        kinds.insert(kind)
            && capability.json_pointer.len() <= 512
            && (capability.json_pointer.is_empty() || capability.json_pointer.starts_with('/'))
            && capability.unit.as_ref().is_none_or(|unit| unit.len() <= 24)
            && capability.options.len() <= 128
            && capability.options.iter().all(|option| option.len() <= 100)
            && command_valid,
        "{}: REST capabilities require unique kinds, a JSON Pointer, bounded units/options and a safe optional command",
        path.display()
    );
    Ok(())
}

fn is_http_url(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

fn valid_headers(headers: &HashMap<String, String>) -> bool {
    headers.len() <= 32
        && headers.iter().all(|(name, value)| {
            name.len() <= 100
                && value.len() <= 4096
                && HeaderName::from_bytes(name.as_bytes()).is_ok()
                && HeaderValue::from_str(value).is_ok()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn resources_require_typed_pointers_and_safe_commands() {
        let valid: Config = toml::from_str(
            r#"[rest]
enabled = true

[[rest.resources]]
id = "air-monitor"
name = "Air monitor"
url = "http://10.0.0.40/state"

[[rest.resources.capabilities]]
kind = "temperature"
json_pointer = "/climate/temperature"
value_type = "number"
unit = "°C"

[rest.resources.capabilities.command]
url = "http://10.0.0.40/target"
method = "PUT"
value_field = "value""#,
        )
        .expect("valid REST config");
        assert!(valid.validate(Path::new("test.toml")).is_ok());

        let unsafe_method: Config = toml::from_str(
            r#"[[rest.resources]]
id = "air-monitor"
name = "Air monitor"
url = "http://10.0.0.40/state"

[[rest.resources.capabilities]]
kind = "temperature"
json_pointer = "not-a-pointer"
value_type = "number"

[rest.resources.capabilities.command]
url = "http://10.0.0.40/target"
method = "DELETE""#,
        )
        .expect("valid TOML shape");
        assert!(unsafe_method.validate(Path::new("test.toml")).is_err());
    }
}

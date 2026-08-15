use crate::domain::UserRole;
use anyhow::Result;
use argon2::PasswordHash;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct AuthConfig {
    pub enabled: bool,
    pub secret: String,
    pub allow_anonymous: bool,
    pub secure_cookies: bool,
    pub session_hours: i64,
    pub max_attempts: usize,
    pub max_ip_attempts: usize,
    pub lockout_seconds: i64,
    pub step_up_minutes: i64,
    pub check_breached_passwords: bool,
    pub passkey_rp_id: Option<String>,
    pub passkey_origin: Option<String>,
    pub passkey_rp_name: String,
    pub mfa_required_roles: Vec<UserRole>,
    pub users: Vec<AuthUserConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct AuthUserConfig {
    pub username: String,
    pub name: String,
    pub password_hash: String,
    pub role: UserRole,
    #[serde(default)]
    pub must_change_password: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            secret: String::new(),
            allow_anonymous: false,
            secure_cookies: false,
            session_hours: 24,
            max_attempts: 5,
            max_ip_attempts: 15,
            lockout_seconds: 300,
            step_up_minutes: 15,
            check_breached_passwords: true,
            passkey_rp_id: None,
            passkey_origin: None,
            passkey_rp_name: "Haven".into(),
            mfa_required_roles: Vec::new(),
            users: Vec::new(),
        }
    }
}

pub(super) fn validate(config: &AuthConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        !config.enabled || config.secret.len() >= 32,
        "{}: enabled authentication requires auth.secret with at least 32 bytes",
        path.display()
    );
    anyhow::ensure!(
        (1..=24 * 30).contains(&config.session_hours),
        "{}: auth.session_hours must be between 1 and 720",
        path.display()
    );
    anyhow::ensure!(
        (3..=20).contains(&config.max_attempts),
        "{}: auth.max_attempts must be between 3 and 20",
        path.display()
    );
    anyhow::ensure!(
        (3..=100).contains(&config.max_ip_attempts),
        "{}: auth.max_ip_attempts must be between 3 and 100",
        path.display()
    );
    anyhow::ensure!(
        (30..=86_400).contains(&config.lockout_seconds),
        "{}: auth.lockout_seconds must be between 30 and 86400",
        path.display()
    );
    anyhow::ensure!(
        (1..=120).contains(&config.step_up_minutes),
        "{}: auth.step_up_minutes must be between 1 and 120",
        path.display()
    );
    anyhow::ensure!(
        config.passkey_rp_id.is_some() == config.passkey_origin.is_some(),
        "{}: auth.passkey_rp_id and auth.passkey_origin must be configured together",
        path.display()
    );
    anyhow::ensure!(
        !config.enabled || config.mfa_required_roles.is_empty() || config.passkey_rp_id.is_some(),
        "{}: enforced MFA requires passkey relying-party configuration",
        path.display()
    );
    if let Some(origin) = &config.passkey_origin {
        let parsed = reqwest::Url::parse(origin).map_err(|error| {
            anyhow::anyhow!(
                "{}: auth.passkey_origin is invalid: {error}",
                path.display()
            )
        })?;
        anyhow::ensure!(
            parsed.scheme() == "https" || parsed.host_str() == Some("localhost"),
            "{}: passkeys require HTTPS, except on localhost",
            path.display()
        );
    }
    validate_users(config, path)?;
    anyhow::ensure!(
        !config.enabled || config.users.iter().any(|user| user.role == UserRole::Owner),
        "{}: enabled authentication requires at least one owner",
        path.display()
    );
    Ok(())
}

fn validate_users(config: &AuthConfig, path: &Path) -> Result<()> {
    let mut usernames = HashSet::new();
    for user in &config.users {
        anyhow::ensure!(
            !user.username.trim().is_empty() && !user.name.trim().is_empty(),
            "{}: auth users require a username and name",
            path.display()
        );
        anyhow::ensure!(
            usernames.insert(user.username.to_lowercase()),
            "{}: auth usernames must be unique",
            path.display()
        );
        PasswordHash::new(&user.password_hash).map_err(|error| {
            anyhow::anyhow!("invalid password hash for {}: {error}", user.username)
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn enabled_auth_requires_a_valid_owner() {
        let without_owner: Config = toml::from_str(
            r#"[auth]
enabled = true
secret = "test-auth-secret-that-is-at-least-32-bytes"
session_hours = 24"#,
        )
        .expect("valid syntax");
        assert!(without_owner.validate(Path::new("test.toml")).is_err());

        let with_owner: Config = toml::from_str(
            r#"[auth]
enabled = true
secret = "test-auth-secret-that-is-at-least-32-bytes"
session_hours = 24

[[auth.users]]
username = "luna"
name = "Luna"
password_hash = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHRzYWx0c2FsdA$Z1yP8xlQ120iJzIN2A7V6bu9a3E8NeJHx0VjUdHYN8M"
role = "owner""#,
        )
        .expect("valid auth config");
        assert!(with_owner.validate(Path::new("test.toml")).is_ok());
    }
}

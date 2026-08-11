use crate::integrations::google_translate::{supported_language, valid_tld};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct GoogleTranslateConfig {
    pub enabled: bool,
    pub language: String,
    pub tld: String,
    pub cache_entries: usize,
    pub public_url: Option<String>,
}

impl Default for GoogleTranslateConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            language: "en-gb".into(),
            tld: "co.uk".into(),
            cache_entries: 32,
            public_url: None,
        }
    }
}

pub(super) fn validate(config: &GoogleTranslateConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        supported_language(&config.language),
        "{}: google_translate.language is not supported",
        path.display()
    );
    anyhow::ensure!(
        valid_tld(&config.tld),
        "{}: google_translate.tld must be a safe Google country domain",
        path.display()
    );
    anyhow::ensure!(
        (4..=128).contains(&config.cache_entries),
        "{}: google_translate.cache_entries must be between 4 and 128",
        path.display()
    );
    if let Some(url) = config.public_url.as_deref() {
        anyhow::ensure!(
            (url.starts_with("http://") || url.starts_with("https://")) && !url.ends_with('/'),
            "{}: google_translate.public_url must be an http(s) origin without a trailing slash",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_hot_reloadable_language_accent_and_cache_settings() {
        let config: Config = toml::from_str(
            "[google_translate]\nenabled = true\nlanguage = 'fr-ca'\ntld = 'ca'\ncache_entries = 16\npublic_url = 'http://10.0.0.2:8080'",
        )
        .expect("valid TOML shape");
        assert!(config.validate(Path::new("test.toml")).is_ok());

        let invalid: Config =
            toml::from_str("[google_translate]\nlanguage = 'made-up'\ntld = 'com.evil.example'")
                .expect("valid TOML shape");
        assert!(invalid.validate(Path::new("test.toml")).is_err());
    }
}

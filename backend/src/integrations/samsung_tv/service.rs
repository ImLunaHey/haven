use super::{SamsungTvDevice, tokens::TokenCache};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path, sync::Arc};
use tokio::sync::{Mutex, RwLock};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SamsungTvDeviceSummary {
    pub address: String,
    pub name: String,
    pub host: String,
    pub model: Option<String>,
    pub mac_address: Option<String>,
    pub power_on: bool,
    pub authorized: bool,
    pub applications: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct SamsungTvAuthorizationInput {
    pub address: String,
}

#[derive(Clone)]
pub struct SamsungTvService {
    status: Arc<RwLock<String>>,
    devices: Arc<RwLock<HashMap<String, SamsungTvDevice>>>,
    tokens: Arc<Mutex<TokenCache>>,
}

impl Default for SamsungTvService {
    fn default() -> Self {
        Self {
            status: Arc::new(RwLock::new("disabled".into())),
            devices: Arc::new(RwLock::new(HashMap::new())),
            tokens: Arc::new(Mutex::new(TokenCache::default())),
        }
    }
}

impl SamsungTvService {
    pub async fn status(&self) -> String {
        self.status.read().await.clone()
    }

    pub async fn set_status(&self, status: &str) {
        *self.status.write().await = status.into();
    }

    pub async fn replace_devices(&self, devices: HashMap<String, SamsungTvDevice>) {
        *self.devices.write().await = devices;
    }

    pub async fn clear(&self) {
        self.devices.write().await.clear();
    }

    pub async fn device(&self, address: &str) -> Option<SamsungTvDevice> {
        self.devices.read().await.get(address).cloned()
    }

    pub async fn update_device(&self, address: &str, device: SamsungTvDevice) {
        self.devices.write().await.insert(address.into(), device);
    }

    pub async fn token(&self, storage: &Path, id: &str) -> Result<Option<String>> {
        self.tokens.lock().await.token(storage, id).await
    }

    pub async fn token_count(&self, storage: &Path) -> Result<usize> {
        self.tokens.lock().await.count(storage).await
    }

    pub async fn remember_token(&self, storage: &Path, id: &str, token: String) -> Result<()> {
        self.tokens.lock().await.remember(storage, id, token).await
    }

    pub async fn forget_token(&self, storage: &Path, id: &str) -> Result<()> {
        self.tokens.lock().await.forget(storage, id).await
    }

    pub async fn summaries(&self) -> Vec<SamsungTvDeviceSummary> {
        let mut summaries = self
            .devices
            .read()
            .await
            .iter()
            .map(|(address, device)| summary(address, device))
            .collect::<Vec<_>>();
        summaries.sort_by(|left, right| left.name.cmp(&right.name));
        summaries
    }
}

pub(super) fn summary(address: &str, device: &SamsungTvDevice) -> SamsungTvDeviceSummary {
    SamsungTvDeviceSummary {
        address: address.into(),
        name: device.name.clone(),
        host: device.host.clone(),
        model: device.model.clone(),
        mac_address: device.mac.clone(),
        power_on: device.power_on,
        authorized: device.authorized,
        applications: device.apps.iter().map(|app| app.name.clone()).collect(),
    }
}

pub(super) fn storage_path(value: &str) -> Result<&Path> {
    let path = Path::new(value.trim());
    anyhow::ensure!(
        !path.as_os_str().is_empty(),
        "Samsung TV token-storage path is empty"
    );
    anyhow::ensure!(
        !path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir)),
        "Samsung TV token-storage path cannot traverse parent directories"
    );
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::samsung_tv::SamsungTvApp;

    #[test]
    fn public_summary_never_contains_the_authorization_token() {
        let device = SamsungTvDevice {
            id: "tv".into(),
            name: "TV".into(),
            host: "10.0.0.42".into(),
            port: 8002,
            mac: None,
            model: Some("QN90".into()),
            software_version: None,
            network_type: None,
            resolution: None,
            frame_tv: false,
            power_on: true,
            authorized: true,
            apps: vec![SamsungTvApp {
                id: "secret-app-id".into(),
                name: "Netflix".into(),
            }],
        };
        let value = serde_json::to_value(summary("samsung-tv:tv", &device)).expect("serialize");
        assert_eq!(value["applications"], serde_json::json!(["Netflix"]));
        assert!(value.get("token").is_none());
        assert!(!value.to_string().contains("secret-app-id"));
    }

    #[test]
    fn token_storage_may_not_escape_its_configured_directory() {
        assert!(storage_path("data/tokens.json").is_ok());
        assert!(storage_path("../tokens.json").is_err());
    }
}

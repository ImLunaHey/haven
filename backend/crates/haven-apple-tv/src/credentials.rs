use crate::{Device, Error, Protocol, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub(crate) struct HapCredentials {
    pub(crate) accessory_public_key: [u8; 32],
    pub(crate) controller_secret_key: [u8; 32],
    pub(crate) accessory_id: Vec<u8>,
    pub(crate) controller_id: Vec<u8>,
}

impl HapCredentials {
    pub(crate) fn parse(value: &str) -> Result<Self> {
        let parts = value.split(':').collect::<Vec<_>>();
        if parts.len() != 4 {
            return Err(Error::Credentials(
                "expected four HAP credential fields".into(),
            ));
        }
        let decode = |part: &str| {
            hex::decode(part)
                .map_err(|_| Error::Credentials("credential contains invalid hex".into()))
        };
        let accessory_public_key = decode(parts[0])?
            .try_into()
            .map_err(|_| Error::Credentials("accessory public key is not 32 bytes".into()))?;
        let controller_secret_key = decode(parts[1])?
            .try_into()
            .map_err(|_| Error::Credentials("controller secret key is not 32 bytes".into()))?;
        let accessory_id = decode(parts[2])?;
        let controller_id = decode(parts[3])?;
        if accessory_id.is_empty() || controller_id.is_empty() {
            return Err(Error::Credentials(
                "pairing identifiers must not be empty".into(),
            ));
        }
        Ok(Self {
            accessory_public_key,
            controller_secret_key,
            accessory_id,
            controller_id,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct NativeStore {
    version: u8,
    #[serde(default)]
    devices: Vec<StoredDevice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct StoredDevice {
    #[serde(default)]
    identifiers: Vec<String>,
    #[serde(default)]
    protocols: BTreeMap<String, StoredProtocol>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct StoredProtocol {
    identifier: Option<String>,
    credentials: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LegacyStore {
    #[serde(default)]
    devices: Vec<LegacyDevice>,
}

#[derive(Debug, Deserialize)]
struct LegacyDevice {
    #[serde(default)]
    protocols: BTreeMap<String, StoredProtocol>,
}

#[derive(Debug, Clone)]
pub struct CredentialStore {
    path: PathBuf,
    data: NativeStore,
}

impl CredentialStore {
    pub async fn load(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let data = match tokio::fs::read(&path).await {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| {
                Error::Storage(format!("could not parse {}: {error}", path.display()))
            })?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => NativeStore {
                version: 1,
                devices: Vec::new(),
            },
            Err(error) => {
                return Err(Error::Storage(format!(
                    "could not read {}: {error}",
                    path.display()
                )));
            }
        };
        Ok(Self { path, data })
    }

    pub async fn load_with_legacy_import(
        path: impl Into<PathBuf>,
        legacy_path: impl AsRef<Path>,
    ) -> Result<Self> {
        let mut store = Self::load(path).await?;
        if store.data.devices.is_empty() {
            if let Ok(bytes) = tokio::fs::read(legacy_path.as_ref()).await {
                let legacy: LegacyStore = serde_json::from_slice(&bytes).map_err(|error| {
                    Error::Storage(format!(
                        "could not import legacy Apple TV pairings: {error}"
                    ))
                })?;
                store.data.devices = legacy
                    .devices
                    .into_iter()
                    .map(|device| {
                        let identifiers = device
                            .protocols
                            .values()
                            .filter_map(|protocol| protocol.identifier.clone())
                            .collect();
                        StoredDevice {
                            identifiers,
                            protocols: device.protocols,
                        }
                    })
                    .collect();
                if !store.data.devices.is_empty() {
                    store.save().await?;
                }
            }
        }
        Ok(store)
    }

    pub fn apply_to(&self, devices: &mut [Device]) {
        for device in devices {
            let paired = [Protocol::Companion, Protocol::AirPlay, Protocol::Raop]
                .into_iter()
                .filter(|protocol| self.credential_for(device, *protocol).is_some())
                .collect::<std::collections::HashSet<_>>();
            for service in &mut device.services {
                service.paired = paired.contains(&service.protocol);
            }
        }
    }

    pub(crate) fn companion_credentials(&self, device: &Device) -> Result<HapCredentials> {
        let raw = self
            .credential_for(device, Protocol::Companion)
            .ok_or_else(|| Error::Credentials("Companion pairing is missing".into()))?;
        HapCredentials::parse(raw)
    }

    pub async fn forget(&mut self, device: &Device) -> Result<()> {
        self.data
            .devices
            .retain(|stored| !matches_device(stored, device));
        self.save().await
    }

    pub async fn finish_companion_pairing(
        &mut self,
        session: crate::PairingSession,
        pin: &str,
    ) -> Result<Device> {
        let completed = session.finish(pin).await?;
        let device = completed.device.clone();
        self.save_companion(
            &completed.device,
            completed.identifier,
            completed.credentials,
        )
        .await?;
        Ok(device)
    }

    pub(crate) async fn save_companion(
        &mut self,
        device: &Device,
        identifier: String,
        credentials: String,
    ) -> Result<()> {
        let index = self
            .data
            .devices
            .iter()
            .position(|stored| matches_device(stored, device));
        let index = index.unwrap_or_else(|| {
            self.data.devices.push(StoredDevice {
                identifiers: device.identifiers.clone(),
                protocols: BTreeMap::new(),
            });
            self.data.devices.len() - 1
        });
        let stored = &mut self.data.devices[index];
        stored
            .identifiers
            .extend(device.identifiers.iter().cloned());
        stored.identifiers.sort();
        stored.identifiers.dedup();
        stored.protocols.insert(
            Protocol::Companion.as_str().into(),
            StoredProtocol {
                identifier: Some(identifier),
                credentials: Some(credentials),
            },
        );
        self.save().await
    }

    fn credential_for(&self, device: &Device, protocol: Protocol) -> Option<&str> {
        self.data
            .devices
            .iter()
            .find(|stored| matches_device(stored, device))?
            .protocols
            .get(protocol.as_str())?
            .credentials
            .as_deref()
    }

    async fn save(&self) -> Result<()> {
        if let Some(parent) = self
            .path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
        {
            tokio::fs::create_dir_all(parent).await.map_err(|error| {
                Error::Storage(format!("could not create {}: {error}", parent.display()))
            })?;
        }
        let bytes = serde_json::to_vec_pretty(&self.data)
            .map_err(|error| Error::Storage(format!("could not encode pairings: {error}")))?;
        tokio::fs::write(&self.path, bytes).await.map_err(|error| {
            Error::Storage(format!("could not write {}: {error}", self.path.display()))
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            tokio::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o600))
                .await
                .map_err(|error| {
                    Error::Storage(format!(
                        "could not protect {}: {error}",
                        self.path.display()
                    ))
                })?;
        }
        Ok(())
    }
}

fn matches_device(stored: &StoredDevice, device: &Device) -> bool {
    let matches = |left: &str, right: &str| normalize(left) == normalize(right);
    stored.identifiers.iter().any(|stored_id| {
        matches(stored_id, &device.identifier)
            || device
                .identifiers
                .iter()
                .any(|device_id| matches(stored_id, device_id))
    }) || stored
        .protocols
        .values()
        .filter_map(|protocol| protocol.identifier.as_deref())
        .any(|stored_id| {
            matches(stored_id, &device.identifier)
                || device
                    .identifiers
                    .iter()
                    .any(|device_id| matches(stored_id, device_id))
        })
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|value| value.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_existing_hap_credential_shape_without_logging_secret_material() {
        let value = format!(
            "{}:{}:{}:{}",
            "11".repeat(32),
            "22".repeat(32),
            hex::encode("accessory"),
            hex::encode("controller")
        );
        let parsed = HapCredentials::parse(&value).expect("credentials");
        assert_eq!(parsed.accessory_id, b"accessory");
        assert_eq!(parsed.controller_id, b"controller");
    }
}

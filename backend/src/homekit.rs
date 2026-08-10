use crate::{
    config::HomeKitConfig,
    domain::{
        CapabilityKind, CapabilityValue, HomeKitAccessorySummary, HomeKitControllerState,
        HomeKitControllerStatus, HomeKitPairInput,
    },
    integrations,
};
use arc_swap::ArcSwap;
use hap_controller::{
    AccessoryHandle, CharacteristicType, Discovered, HapController, JsonFileStore,
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use thiserror::Error;
use tokio::sync::{Mutex, RwLock, mpsc};

mod accessory;
mod codec;
mod events;

use codec::{accessory_summary, command_key, command_value};
pub(crate) use events::RuntimeEvent as HomeKitRuntimeEvent;
use events::send_availability;

#[derive(Debug, Clone)]
pub struct HomeKitObservationBatch {
    pub address: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub observations: Vec<integrations::ObservedCapability>,
}

#[derive(Debug, Clone)]
struct CommandTarget {
    accessory_id: String,
    aid: u64,
    iid: u64,
    characteristic: CharacteristicType,
}

#[derive(Clone)]
pub struct HomeKitService {
    controller: Arc<Mutex<Option<HapController>>>,
    status: Arc<RwLock<HomeKitControllerStatus>>,
    discovered: Arc<RwLock<HashMap<String, Discovered>>>,
    handles: Arc<RwLock<HashMap<String, Arc<Mutex<AccessoryHandle>>>>>,
    commands: Arc<RwLock<HashMap<String, CommandTarget>>>,
    accessory_addresses: Arc<RwLock<HashMap<String, HashSet<String>>>>,
    active_config: Arc<RwLock<HomeKitConfig>>,
    operation: Arc<Mutex<()>>,
    events: mpsc::UnboundedSender<HomeKitRuntimeEvent>,
    generation: Arc<AtomicU64>,
}

#[derive(Debug, Error)]
pub enum HomeKitError {
    #[error("the HomeKit controller is not ready")]
    ControllerUnavailable,
    #[error("the selected HomeKit accessory is no longer discoverable")]
    AccessoryNotFound,
    #[error("the HomeKit setup code is invalid")]
    InvalidSetupCode,
    #[error("HomeKit operation failed: {0}")]
    Protocol(String),
    #[error("this HomeKit capability cannot be controlled")]
    UnsupportedCommand,
}

impl HomeKitService {
    pub fn new(config: &HomeKitConfig, events: mpsc::UnboundedSender<HomeKitRuntimeEvent>) -> Self {
        Self {
            controller: Arc::new(Mutex::new(None)),
            status: Arc::new(RwLock::new(status_for(
                config,
                if config.enabled {
                    HomeKitControllerState::Starting
                } else {
                    HomeKitControllerState::Disabled
                },
                if config.enabled {
                    "Waiting for the native HomeKit controller to start."
                } else {
                    "Enable HomeKit Controller to pair accessories directly without a bridge."
                },
                Vec::new(),
                Vec::new(),
            ))),
            discovered: Arc::new(RwLock::new(HashMap::new())),
            handles: Arc::new(RwLock::new(HashMap::new())),
            commands: Arc::new(RwLock::new(HashMap::new())),
            accessory_addresses: Arc::new(RwLock::new(HashMap::new())),
            active_config: Arc::new(RwLock::new(config.clone())),
            operation: Arc::new(Mutex::new(())),
            events,
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn status(&self) -> HomeKitControllerStatus {
        self.status.read().await.clone()
    }

    pub async fn discover(&self) -> Result<HomeKitControllerStatus, HomeKitError> {
        let _operation = self.operation.lock().await;
        let config = self.active_config.read().await.clone();
        let paired = self.paired_ids().await;
        *self.status.write().await = status_for(
            &config,
            HomeKitControllerState::Discovering,
            "Looking for HomeKit accessories over local IP and Bluetooth.",
            paired.clone(),
            self.discovery_summaries().await,
        );
        let found = {
            let controller = self.controller.lock().await;
            let controller = controller
                .as_ref()
                .ok_or(HomeKitError::ControllerUnavailable)?;
            controller
                .discover(Duration::from_secs(config.discovery_seconds))
                .await
                .map_err(|error| HomeKitError::Protocol(error.to_string()))?
        };
        let mut cache = self.discovered.write().await;
        cache.clear();
        cache.extend(
            found
                .into_iter()
                .map(|accessory| (accessory.id().to_owned(), accessory)),
        );
        let discovered = cache.values().map(accessory_summary).collect::<Vec<_>>();
        drop(cache);
        let detail = if discovered.is_empty() {
            "No unpaired accessories answered. Put a HomeKit accessory into pairing mode and scan again."
        } else {
            "Choose an accessory and enter the eight-digit code printed on it."
        };
        let status = status_for(
            &config,
            HomeKitControllerState::Ready,
            detail,
            paired,
            discovered,
        );
        *self.status.write().await = status.clone();
        Ok(status)
    }

    pub async fn pair(
        &self,
        input: HomeKitPairInput,
    ) -> Result<HomeKitControllerStatus, HomeKitError> {
        let setup_code = input.setup_code.trim();
        let digits = setup_code.chars().filter(char::is_ascii_digit).count();
        if digits != 8 || setup_code.len() > 10 {
            return Err(HomeKitError::InvalidSetupCode);
        }
        let _operation = self.operation.lock().await;
        let config = self.active_config.read().await.clone();
        let accessory = self
            .discovered
            .read()
            .await
            .get(input.accessory_id.trim())
            .cloned()
            .ok_or(HomeKitError::AccessoryNotFound)?;
        *self.status.write().await = status_for(
            &config,
            HomeKitControllerState::Pairing,
            &format!("Pairing securely with {}.", accessory.name()),
            self.paired_ids().await,
            self.discovery_summaries().await,
        );
        let handle = {
            let mut controller = self.controller.lock().await;
            controller
                .as_mut()
                .ok_or(HomeKitError::ControllerUnavailable)?
                .pair(&accessory, setup_code)
                .await
                .map_err(|error| HomeKitError::Protocol(error.to_string()))?
        };
        self.register_handle(accessory.id().to_owned(), handle)
            .await?;
        let paired = self.paired_ids().await;
        let discovered = self.discovery_summaries().await;
        let status = status_for(
            &config,
            HomeKitControllerState::Ready,
            "Accessory paired locally. Its capabilities are ready to assign to a room.",
            paired,
            discovered,
        );
        *self.status.write().await = status.clone();
        Ok(status)
    }

    pub async fn command(
        &self,
        address: &str,
        kind: CapabilityKind,
        value: CapabilityValue,
    ) -> Result<(), HomeKitError> {
        let target = self
            .commands
            .read()
            .await
            .get(&command_key(address, &kind))
            .cloned()
            .ok_or(HomeKitError::UnsupportedCommand)?;
        let value =
            command_value(&target.characteristic, value).ok_or(HomeKitError::UnsupportedCommand)?;
        let handle = self
            .handles
            .read()
            .await
            .get(&target.accessory_id)
            .cloned()
            .ok_or(HomeKitError::ControllerUnavailable)?;
        let result = handle
            .lock()
            .await
            .write(target.aid, target.iid, value)
            .await;
        if result.is_ok() {
            send_availability(&self.events, address, true);
        }
        result.map_err(|error| HomeKitError::Protocol(error.to_string()))
    }

    async fn apply_config(&self, config: HomeKitConfig) {
        let _operation = self.operation.lock().await;
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.mark_all_unavailable().await;
        *self.active_config.write().await = config.clone();
        self.discovered.write().await.clear();
        self.handles.write().await.clear();
        self.commands.write().await.clear();
        self.accessory_addresses.write().await.clear();
        *self.controller.lock().await = None;
        if !config.enabled {
            *self.status.write().await = status_for(
                &config,
                HomeKitControllerState::Disabled,
                "Enable HomeKit Controller to pair accessories directly without a bridge.",
                Vec::new(),
                Vec::new(),
            );
            return;
        }
        *self.status.write().await = status_for(
            &config,
            HomeKitControllerState::Starting,
            "Opening the encrypted HomeKit pairing store.",
            Vec::new(),
            Vec::new(),
        );
        let path = Path::new(&config.pairing_storage);
        if let Some(parent) = path.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            self.set_error(
                &config,
                format!("Could not create HomeKit storage: {error}"),
            )
            .await;
            return;
        }
        let controller = match HapController::new(JsonFileStore::new(path)).await {
            Ok(controller) => controller,
            Err(error) => {
                self.set_error(
                    &config,
                    format!("Could not open HomeKit controller: {error}"),
                )
                .await;
                return;
            }
        };
        let paired = controller.paired();
        *self.controller.lock().await = Some(controller);
        *self.status.write().await = status_for(
            &config,
            HomeKitControllerState::Ready,
            "Native HomeKit Controller is ready on the local network.",
            paired.clone(),
            Vec::new(),
        );
        for id in paired {
            let result = {
                let controller = self.controller.lock().await;
                match controller.as_ref() {
                    Some(controller) => controller.connect(&id).await,
                    None => break,
                }
            };
            match result {
                Ok(handle) => {
                    if let Err(error) = self.register_handle(id.clone(), handle).await {
                        tracing::warn!(accessory_id = %id, %error, "could not restore HomeKit accessory");
                    }
                }
                Err(error) => {
                    tracing::warn!(accessory_id = %id, %error, "HomeKit accessory is currently offline")
                }
            }
        }
    }

    async fn set_error(&self, config: &HomeKitConfig, detail: String) {
        *self.status.write().await = status_for(
            config,
            HomeKitControllerState::Error,
            &detail,
            Vec::new(),
            Vec::new(),
        );
    }

    async fn paired_ids(&self) -> Vec<String> {
        self.controller
            .lock()
            .await
            .as_ref()
            .map_or_else(Vec::new, HapController::paired)
    }

    async fn discovery_summaries(&self) -> Vec<HomeKitAccessorySummary> {
        self.discovered
            .read()
            .await
            .values()
            .map(accessory_summary)
            .collect()
    }
}

pub async fn supervise(service: HomeKitService, config: Arc<ArcSwap<crate::config::Config>>) {
    let mut applied: Option<HomeKitConfig> = None;
    let mut interval = tokio::time::interval(Duration::from_secs(1));
    loop {
        interval.tick().await;
        let next = config.load().homekit.clone();
        if applied.as_ref() == Some(&next) {
            continue;
        }
        applied = Some(next.clone());
        service.apply_config(next).await;
    }
}

fn status_for(
    config: &HomeKitConfig,
    state: HomeKitControllerState,
    detail: &str,
    paired_accessories: Vec<String>,
    discovered: Vec<HomeKitAccessorySummary>,
) -> HomeKitControllerStatus {
    HomeKitControllerStatus {
        enabled: config.enabled,
        state,
        paired_accessories,
        discovered,
        detail: detail.into(),
    }
}

use crate::{
    config::HomeKitConfig,
    domain::{
        CapabilityKind, CapabilityValue, HomeKitAccessorySummary, HomeKitControllerState,
        HomeKitControllerStatus, HomeKitPairInput,
    },
    integrations,
};
use arc_swap::ArcSwap;
use futures::StreamExt;
use hap_controller::{
    Accessory, AccessoryHandle, CharValue, CharacteristicType, Discovered, HapController,
    JsonFileStore,
};
use std::{collections::HashMap, path::Path, sync::Arc, time::Duration};
use thiserror::Error;
use tokio::sync::{Mutex, RwLock, mpsc};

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
    active_config: Arc<RwLock<HomeKitConfig>>,
    operation: Arc<Mutex<()>>,
    observations: mpsc::UnboundedSender<HomeKitObservationBatch>,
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
    pub fn new(
        config: &HomeKitConfig,
        observations: mpsc::UnboundedSender<HomeKitObservationBatch>,
    ) -> Self {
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
            active_config: Arc::new(RwLock::new(config.clone())),
            operation: Arc::new(Mutex::new(())),
            observations,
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
        handle
            .lock()
            .await
            .write(target.aid, target.iid, value)
            .await
            .map_err(|error| HomeKitError::Protocol(error.to_string()))
    }

    async fn apply_config(&self, config: HomeKitConfig) {
        let _operation = self.operation.lock().await;
        *self.active_config.write().await = config.clone();
        self.discovered.write().await.clear();
        self.handles.write().await.clear();
        self.commands.write().await.clear();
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

    async fn register_handle(
        &self,
        accessory_id: String,
        mut handle: AccessoryHandle,
    ) -> Result<(), HomeKitError> {
        let accessories = handle
            .accessories()
            .await
            .map_err(|error| HomeKitError::Protocol(error.to_string()))?
            .to_vec();
        let mut event_targets = HashMap::new();
        let mut poll_ids = Vec::new();
        let mut batches = Vec::new();
        for accessory in &accessories {
            let address = accessory_address(&accessory_id, accessory.aid);
            let name = characteristic_text(accessory, CharacteristicType::Name)
                .unwrap_or_else(|| format!("HomeKit accessory {}", accessory.aid));
            let manufacturer = characteristic_text(accessory, CharacteristicType::Manufacturer);
            let model = characteristic_text(accessory, CharacteristicType::Model);
            let mut observations = Vec::new();
            for service in &accessory.services {
                for characteristic in &service.characteristics {
                    let Some((kind, value, unit)) =
                        observation(&characteristic.char_type, characteristic.value.as_ref())
                    else {
                        continue;
                    };
                    let writable = characteristic.perms.write;
                    observations.push(integrations::ObservedCapability {
                        name: None,
                        kind: kind.clone(),
                        value,
                        unit,
                        writable,
                        options: Vec::new(),
                    });
                    event_targets.insert(
                        (accessory.aid, characteristic.iid),
                        (address.clone(), kind.clone(), writable),
                    );
                    if characteristic.perms.read {
                        poll_ids.push((accessory.aid, characteristic.iid));
                    }
                    if writable {
                        self.commands.write().await.insert(
                            command_key(&address, &kind),
                            CommandTarget {
                                accessory_id: accessory_id.clone(),
                                aid: accessory.aid,
                                iid: characteristic.iid,
                                characteristic: characteristic.char_type.clone(),
                            },
                        );
                    }
                    if characteristic.perms.events
                        && let Err(error) =
                            handle.subscribe(accessory.aid, characteristic.iid).await
                    {
                        tracing::debug!(%error, "HomeKit characteristic does not accept subscriptions");
                    }
                }
            }
            if !observations.is_empty() {
                batches.push(HomeKitObservationBatch {
                    address,
                    name,
                    manufacturer,
                    model,
                    observations,
                });
            }
        }
        let mut events = Box::pin(handle.events());
        let event_sender = self.observations.clone();
        let event_map = event_targets.clone();
        tokio::spawn(async move {
            while let Some(event) = events.next().await {
                emit_observation(
                    &event_sender,
                    &event_map,
                    event.aid,
                    event.iid,
                    &event.value,
                );
            }
        });
        let handle = Arc::new(Mutex::new(handle));
        self.handles
            .write()
            .await
            .insert(accessory_id, handle.clone());
        let poll_sender = self.observations.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                interval.tick().await;
                let readings = handle.lock().await.read_many(&poll_ids).await;
                match readings {
                    Ok(readings) => {
                        for ((aid, iid), value) in readings {
                            emit_observation(&poll_sender, &event_targets, aid, iid, &value);
                        }
                    }
                    Err(error) => {
                        tracing::debug!(%error, "HomeKit heartbeat read failed");
                    }
                }
            }
        });
        for batch in batches {
            let _ = self.observations.send(batch);
        }
        Ok(())
    }
}

fn emit_observation(
    sender: &mpsc::UnboundedSender<HomeKitObservationBatch>,
    targets: &HashMap<(u64, u64), (String, CapabilityKind, bool)>,
    aid: u64,
    iid: u64,
    raw: &CharValue,
) {
    let Some((address, kind, writable)) = targets.get(&(aid, iid)) else {
        return;
    };
    let Some((_, value, unit)) = observation_from_value(kind, raw) else {
        return;
    };
    let _ = sender.send(HomeKitObservationBatch {
        address: address.clone(),
        name: "HomeKit accessory".into(),
        manufacturer: None,
        model: None,
        observations: vec![integrations::ObservedCapability {
            name: None,
            kind: kind.clone(),
            value,
            unit,
            writable: *writable,
            options: Vec::new(),
        }],
    });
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

fn accessory_summary(accessory: &Discovered) -> HomeKitAccessorySummary {
    HomeKitAccessorySummary {
        id: accessory.id().to_owned(),
        name: accessory.name().to_owned(),
        paired: accessory.paired(),
        category: accessory.category(),
        transport: match accessory {
            Discovered::Ip(_) => "ip",
            Discovered::Ble(_) => "bluetooth",
        }
        .into(),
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

fn characteristic_text(accessory: &Accessory, kind: CharacteristicType) -> Option<String> {
    accessory
        .services
        .iter()
        .flat_map(|service| &service.characteristics)
        .find(|characteristic| characteristic.char_type == kind)
        .and_then(|characteristic| match characteristic.value.as_ref() {
            Some(CharValue::Str(value)) if !value.trim().is_empty() => Some(value.clone()),
            _ => None,
        })
}

fn observation(
    characteristic: &CharacteristicType,
    value: Option<&CharValue>,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    let (kind, unit) = match characteristic {
        CharacteristicType::CurrentTemperature => (CapabilityKind::Temperature, Some("°C")),
        CharacteristicType::CurrentRelativeHumidity => (CapabilityKind::Humidity, Some("%")),
        CharacteristicType::On => (CapabilityKind::Switch, None),
        CharacteristicType::Brightness => (CapabilityKind::Brightness, Some("%")),
        CharacteristicType::MotionDetected => (CapabilityKind::Motion, None),
        CharacteristicType::OccupancyDetected => (CapabilityKind::Occupancy, None),
        CharacteristicType::CurrentAmbientLightLevel => (CapabilityKind::Illuminance, Some("lx")),
        CharacteristicType::BatteryLevel => (CapabilityKind::Battery, Some("%")),
        CharacteristicType::StatusLowBattery => (CapabilityKind::BatteryLow, None),
        CharacteristicType::ContactSensorState => (CapabilityKind::Contact, None),
        CharacteristicType::LeakDetected => (CapabilityKind::MoistureDetected, None),
        CharacteristicType::SmokeDetected => (CapabilityKind::Smoke, None),
        CharacteristicType::CarbonMonoxideDetected => (CapabilityKind::CarbonMonoxide, None),
        CharacteristicType::CarbonDioxideLevel => (CapabilityKind::CarbonDioxide, Some("ppm")),
        CharacteristicType::AirQuality => (CapabilityKind::AirQuality, None),
        CharacteristicType::TargetTemperature => (CapabilityKind::TargetTemperature, Some("°C")),
        CharacteristicType::CurrentPosition | CharacteristicType::TargetPosition => {
            (CapabilityKind::CoverPosition, Some("%"))
        }
        CharacteristicType::RotationSpeed => (CapabilityKind::FanPercentage, Some("%")),
        CharacteristicType::Active => (CapabilityKind::Fan, None),
        CharacteristicType::LockCurrentState | CharacteristicType::LockTargetState => {
            (CapabilityKind::Lock, None)
        }
        CharacteristicType::ColorTemperature => (CapabilityKind::ColorTemperature, Some("mired")),
        CharacteristicType::Hue => (CapabilityKind::ColorHue, Some("°")),
        CharacteristicType::Saturation => (CapabilityKind::ColorSaturation, Some("%")),
        _ => return None,
    };
    let (_, value, _) = observation_from_value(&kind, value?)?;
    Some((kind, value, unit.map(str::to_owned)))
}

fn observation_from_value(
    kind: &CapabilityKind,
    value: &CharValue,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    let boolean = || match value {
        CharValue::Bool(value) => Some(*value),
        CharValue::Uint(value) => Some(*value != 0),
        CharValue::Int(value) => Some(*value != 0),
        _ => None,
    };
    let numeric = || match value {
        CharValue::Float(value) => Some(*value),
        CharValue::Uint(value) => Some(*value as f64),
        CharValue::Int(value) => Some(*value as f64),
        _ => None,
    };
    let capability_value = match kind {
        CapabilityKind::Switch
        | CapabilityKind::Motion
        | CapabilityKind::Occupancy
        | CapabilityKind::BatteryLow
        | CapabilityKind::Contact
        | CapabilityKind::MoistureDetected
        | CapabilityKind::Smoke
        | CapabilityKind::Fan
        | CapabilityKind::Lock => CapabilityValue::Boolean(boolean()?),
        _ => CapabilityValue::Number(numeric()?),
    };
    Some((kind.clone(), capability_value, None))
}

fn command_value(kind: &CharacteristicType, value: CapabilityValue) -> Option<CharValue> {
    match (kind, value) {
        (CharacteristicType::On, CapabilityValue::Boolean(value)) => Some(CharValue::Bool(value)),
        (CharacteristicType::Active, CapabilityValue::Boolean(value)) => {
            Some(CharValue::Uint(u64::from(value)))
        }
        (CharacteristicType::LockTargetState, CapabilityValue::Boolean(value)) => {
            Some(CharValue::Uint(u64::from(value)))
        }
        (
            CharacteristicType::Brightness
            | CharacteristicType::TargetPosition
            | CharacteristicType::ColorTemperature,
            CapabilityValue::Number(value),
        ) => Some(CharValue::Uint(value.max(0.0).round() as u64)),
        (
            CharacteristicType::TargetTemperature
            | CharacteristicType::RotationSpeed
            | CharacteristicType::Hue
            | CharacteristicType::Saturation,
            CapabilityValue::Number(value),
        ) if value.is_finite() => Some(CharValue::Float(value)),
        _ => None,
    }
}

fn accessory_address(accessory_id: &str, aid: u64) -> String {
    format!("homekit:{accessory_id}:{aid}")
}

fn command_key(address: &str, kind: &CapabilityKind) -> String {
    format!("{address}:{kind:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_homekit_sensor_and_control_values_into_core_capabilities() {
        assert_eq!(
            observation(
                &CharacteristicType::CurrentTemperature,
                Some(&CharValue::Float(22.25))
            ),
            Some((
                CapabilityKind::Temperature,
                CapabilityValue::Number(22.25),
                Some("°C".into())
            ))
        );
        assert_eq!(
            command_value(
                &CharacteristicType::LockTargetState,
                CapabilityValue::Boolean(true)
            ),
            Some(CharValue::Uint(1))
        );
    }

    #[test]
    fn rejects_characteristics_that_are_protocol_metadata_only() {
        assert!(
            observation(
                &CharacteristicType::SerialNumber,
                Some(&CharValue::Str("123".into()))
            )
            .is_none()
        );
    }
}

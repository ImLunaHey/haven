use std::collections::{BTreeSet, HashMap};

use btleplug::{
    api::{Central, CharPropFlags, Characteristic, Manager as _, Peripheral as _, ScanFilter},
    platform::Manager,
};
use futures::StreamExt;
use uuid::Uuid;

use super::gatt_codec;
use crate::{
    app_state::{AppState, BluetoothGattCommandTarget},
    config,
    integration_ingest::{ingest_availability, ingest_observations},
};

pub(crate) async fn supervisor(state: AppState) {
    let mut applied: Option<config::BluetoothConfig> = None;
    let mut tasks: Vec<tokio::task::JoinHandle<()>> = Vec::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(2));
    loop {
        tick.tick().await;
        let next = state.config.load().bluetooth.clone();
        if applied.as_ref() == Some(&next) {
            continue;
        }
        for task in tasks.drain(..) {
            task.abort();
        }
        if let Some(previous) = applied.replace(next.clone()) {
            for device in previous.gatt_devices {
                mark_disconnected(&state, &device).await;
            }
        }
        state.bluetooth_gatt_commands.write().await.clear();
        if !next.enabled || !next.active_scan || next.gatt_devices.is_empty() {
            continue;
        }
        let Some(adapter) = configured_adapter(&next).await else {
            applied = None;
            continue;
        };
        if let Err(error) = adapter.start_scan(ScanFilter::default()).await {
            tracing::warn!(%error, "could not start active Bluetooth GATT scan");
            applied = None;
            continue;
        }
        for device in next.gatt_devices {
            let task_state = state.clone();
            let task_adapter = adapter.clone();
            tasks.push(tokio::spawn(async move {
                device_loop(task_state, task_adapter, device).await;
            }));
        }
    }
}

async fn configured_adapter(
    config: &config::BluetoothConfig,
) -> Option<btleplug::platform::Adapter> {
    let manager = Manager::new()
        .await
        .map_err(|error| {
            tracing::warn!(%error, "could not create Bluetooth GATT manager");
        })
        .ok()?;
    let adapters = manager
        .adapters()
        .await
        .map_err(|error| {
            tracing::warn!(%error, "could not list Bluetooth adapters for GATT");
        })
        .ok()?;
    if config.adapter == "auto" {
        return adapters.into_iter().next();
    }
    for adapter in adapters {
        if adapter
            .adapter_info()
            .await
            .is_ok_and(|name| name.contains(&config.adapter))
        {
            return Some(adapter);
        }
    }
    tracing::warn!(adapter = %config.adapter, "configured Bluetooth adapter was not found");
    None
}

async fn device_loop(
    state: AppState,
    adapter: btleplug::platform::Adapter,
    config: config::BluetoothGattDeviceConfig,
) {
    loop {
        if let Err(error) = session(&state, &adapter, &config).await {
            tracing::warn!(device = %config.name, %error, "Bluetooth GATT session disconnected");
        }
        mark_disconnected(&state, &config).await;
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}

async fn mark_disconnected(state: &AppState, config: &config::BluetoothGattDeviceConfig) {
    let address = device_address(config);
    state
        .bluetooth_gatt_commands
        .write()
        .await
        .retain(|key, _| !key.starts_with(&format!("{address}:")));
    ingest_availability(state, &address, false, "bluetooth_gatt").await;
}

async fn session(
    state: &AppState,
    adapter: &btleplug::platform::Adapter,
    device_config: &config::BluetoothGattDeviceConfig,
) -> anyhow::Result<()> {
    let peripheral = find_peripheral(adapter, &device_config.address).await?;
    if !peripheral.is_connected().await? {
        tokio::time::timeout(std::time::Duration::from_secs(20), peripheral.connect())
            .await
            .map_err(|_| anyhow::anyhow!("connection timed out"))??;
    }
    peripheral.discover_services().await?;
    let characteristics = peripheral.characteristics();
    let address = device_address(device_config);
    ingest_availability(state, &address, true, "bluetooth_gatt").await;
    let codecs = register_codecs(
        state,
        &peripheral,
        &characteristics,
        &address,
        device_config,
    )
    .await;
    read_characteristics(
        state,
        &peripheral,
        &characteristics,
        &codecs,
        &address,
        device_config,
    )
    .await;
    let mut notifications = peripheral.notifications().await?;
    subscribe(&peripheral, &characteristics, &codecs).await;
    let mut poll =
        tokio::time::interval(std::time::Duration::from_secs(device_config.poll_seconds));
    poll.tick().await;
    loop {
        tokio::select! {
            _ = poll.tick() => {
                if !peripheral.is_connected().await? {
                    anyhow::bail!("device disconnected");
                }
                read_characteristics(state, &peripheral, &characteristics, &codecs, &address, device_config).await;
            }
            Some(notification) = notifications.next() => {
                let Some(codec) = codecs.get(&notification.uuid) else { continue };
                if let Some(observation) = gatt_codec::decode(&notification.value, codec) {
                    ingest_observations(state, &address, &device_config.name, "bluetooth_gatt", None, vec![observation]).await;
                }
            }
            else => anyhow::bail!("notification stream ended"),
        }
    }
}

async fn find_peripheral(
    adapter: &btleplug::platform::Adapter,
    address: &str,
) -> anyhow::Result<btleplug::platform::Peripheral> {
    loop {
        for candidate in adapter.peripherals().await? {
            if candidate.properties().await?.is_some_and(|properties| {
                properties.address.to_string().eq_ignore_ascii_case(address)
            }) {
                return Ok(candidate);
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    }
}

async fn register_codecs(
    state: &AppState,
    peripheral: &btleplug::platform::Peripheral,
    characteristics: &BTreeSet<Characteristic>,
    address: &str,
    device_config: &config::BluetoothGattDeviceConfig,
) -> HashMap<Uuid, config::BluetoothGattCharacteristicConfig> {
    let mut codecs = HashMap::new();
    for characteristic in characteristics {
        let Some(codec) = gatt_codec::codec(characteristic.uuid, device_config) else {
            continue;
        };
        codecs.insert(characteristic.uuid, codec.clone());
        if codec.writable
            && characteristic
                .properties
                .intersects(CharPropFlags::WRITE | CharPropFlags::WRITE_WITHOUT_RESPONSE)
        {
            state.bluetooth_gatt_commands.write().await.insert(
                gatt_codec::command_key(address, &codec.kind),
                BluetoothGattCommandTarget {
                    peripheral: peripheral.clone(),
                    characteristic: characteristic.clone(),
                    codec,
                },
            );
        }
    }
    codecs
}

async fn subscribe(
    peripheral: &btleplug::platform::Peripheral,
    characteristics: &BTreeSet<Characteristic>,
    codecs: &HashMap<Uuid, config::BluetoothGattCharacteristicConfig>,
) {
    for characteristic in characteristics {
        if codecs.contains_key(&characteristic.uuid)
            && characteristic
                .properties
                .intersects(CharPropFlags::NOTIFY | CharPropFlags::INDICATE)
            && let Err(error) = peripheral.subscribe(characteristic).await
        {
            tracing::debug!(%error, uuid = %characteristic.uuid, "GATT notification is unavailable; polling remains active");
        }
    }
}

async fn read_characteristics(
    state: &AppState,
    peripheral: &btleplug::platform::Peripheral,
    characteristics: &BTreeSet<Characteristic>,
    codecs: &HashMap<Uuid, config::BluetoothGattCharacteristicConfig>,
    address: &str,
    device_config: &config::BluetoothGattDeviceConfig,
) {
    let mut observations = Vec::new();
    for characteristic in characteristics {
        let Some(codec) = codecs.get(&characteristic.uuid) else {
            continue;
        };
        if !characteristic.properties.contains(CharPropFlags::READ) {
            continue;
        }
        match peripheral.read(characteristic).await {
            Ok(bytes) => {
                if let Some(observation) = gatt_codec::decode(&bytes, codec) {
                    observations.push(observation);
                }
            }
            Err(error) => {
                tracing::debug!(%error, uuid = %characteristic.uuid, "GATT characteristic read failed");
            }
        }
    }
    if !observations.is_empty() {
        ingest_observations(
            state,
            address,
            &device_config.name,
            "bluetooth_gatt",
            None,
            observations,
        )
        .await;
    }
}

fn device_address(config: &config::BluetoothGattDeviceConfig) -> String {
    format!("bluetooth-gatt:{}", config.address.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_addresses_are_normalised_for_lifecycle_matching() {
        let config = config::BluetoothGattDeviceConfig {
            address: "aa:bb:cc:dd:ee:ff".into(),
            ..config::BluetoothGattDeviceConfig::default()
        };
        assert_eq!(device_address(&config), "bluetooth-gatt:AA:BB:CC:DD:EE:FF");
    }
}

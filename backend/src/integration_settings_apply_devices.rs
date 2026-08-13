use std::collections::HashMap;

use crate::{
    EspHomeDeviceSettingsInput, ShellyDeviceSettingsInput, TasmotaDeviceSettingsInput,
    WledDeviceSettingsInput, config,
};

pub(crate) fn apply_esphome(
    config: &mut config::EspHomeConfig,
    enabled: bool,
    reconnect_seconds: u64,
    connect_timeout_seconds: u64,
    devices: Vec<EspHomeDeviceSettingsInput>,
) {
    let encryption_keys = config
        .devices
        .iter()
        .map(|device| (device.id.clone(), device.encryption_key.clone()))
        .collect::<HashMap<_, _>>();
    config.enabled = enabled;
    config.reconnect_seconds = reconnect_seconds;
    config.connect_timeout_seconds = connect_timeout_seconds;
    config.devices = devices
        .into_iter()
        .map(|device| config::EspHomeDeviceConfig {
            encryption_key: device
                .encryption_key
                .unwrap_or_else(|| encryption_keys.get(&device.id).cloned().unwrap_or_default()),
            id: device.id.trim().into(),
            name: device.name.trim().into(),
            host: device.host.trim().into(),
            port: device.port,
        })
        .collect();
}

pub(crate) fn apply_wled(
    config: &mut config::WledConfig,
    enabled: bool,
    poll_seconds: u64,
    reconnect_seconds: u64,
    timeout_seconds: u64,
    devices: Vec<WledDeviceSettingsInput>,
) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.reconnect_seconds = reconnect_seconds;
    config.timeout_seconds = timeout_seconds;
    config.devices = devices
        .into_iter()
        .map(|device| config::WledDeviceConfig {
            id: device.id.trim().into(),
            name: device.name.trim().into(),
            base_url: device.base_url.trim().trim_end_matches('/').into(),
            verify_tls: device.verify_tls,
        })
        .collect();
}

pub(crate) fn apply_tasmota(
    config: &mut config::TasmotaConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    devices: Vec<TasmotaDeviceSettingsInput>,
) {
    let passwords = config
        .devices
        .iter()
        .map(|device| (device.id.clone(), device.password.clone()))
        .collect::<HashMap<_, _>>();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.devices = devices
        .into_iter()
        .map(|device| config::TasmotaDeviceConfig {
            password: device
                .password
                .unwrap_or_else(|| passwords.get(&device.id).cloned().unwrap_or_default()),
            id: device.id.trim().into(),
            name: device.name.trim().into(),
            base_url: device.base_url.trim().trim_end_matches('/').into(),
            username: device.username.trim().into(),
            verify_tls: device.verify_tls,
        })
        .collect();
}

pub(crate) fn apply_shelly(
    config: &mut config::ShellyConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    devices: Vec<ShellyDeviceSettingsInput>,
) {
    let passwords = config
        .devices
        .iter()
        .map(|device| (device.id.clone(), device.password.clone()))
        .collect::<HashMap<_, _>>();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.devices = devices
        .into_iter()
        .map(|device| config::ShellyDeviceConfig {
            password: device
                .password
                .unwrap_or_else(|| passwords.get(&device.id).cloned().unwrap_or_default()),
            id: device.id.trim().to_owned(),
            name: device.name.trim().to_owned(),
            base_url: device.base_url.trim().trim_end_matches('/').to_owned(),
            verify_tls: device.verify_tls,
        })
        .collect();
}

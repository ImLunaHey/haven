use crate::*;

fn snapshot(config: &Config, config_writable: bool) -> IntegrationSettings {
    IntegrationSettings {
        config_writable,
        zigbee: ZigbeeIntegrationSettings {
            enabled: config.zigbee.enabled,
            transport: config.zigbee.transport.clone(),
            channel: config.zigbee.channel,
        },
        bluetooth: BluetoothIntegrationSettings {
            enabled: config.bluetooth.enabled,
            adapter: config.bluetooth.adapter.clone(),
            active_scan: config.bluetooth.active_scan,
            encrypted_device_count: config.bluetooth.keys.len(),
            gatt_device_count: config.bluetooth.gatt_devices.len(),
        },
        matter: MatterIntegrationSettings {
            enabled: config.matter.enabled,
            production_attestation: !config.matter.allow_test_roots
                && !config.matter.paa_roots.trim().is_empty()
                && !config.matter.cd_roots.trim().is_empty(),
            allow_test_roots: config.matter.allow_test_roots,
            paa_roots: config.matter.paa_roots.clone(),
            cd_roots: config.matter.cd_roots.clone(),
            paa_roots_configured: !config.matter.paa_roots.trim().is_empty(),
            cd_roots_configured: !config.matter.cd_roots.trim().is_empty(),
            thread_credentials_configured: !config.matter.thread_dataset_hex.trim().is_empty(),
            wifi_credentials_configured: !config.matter.wifi_ssid.trim().is_empty(),
        },
        homekit: HomeKitIntegrationSettings {
            enabled: config.homekit.enabled,
            pairing_storage: config.homekit.pairing_storage.clone(),
        },
        zwave: ZWaveIntegrationSettings {
            enabled: config.zwave.enabled,
            serial_port: config.zwave.serial_port.clone(),
            driver_script: config.zwave.driver_script.clone(),
            cache_dir: config.zwave.cache_dir.clone(),
            security_keys_configured: zwave_keys_configured(&config.zwave),
        },
        shelly: ShellyIntegrationSettings {
            enabled: config.shelly.enabled,
            poll_seconds: config.shelly.poll_seconds,
            timeout_seconds: config.shelly.timeout_seconds,
            devices: config
                .shelly
                .devices
                .iter()
                .map(|device| ShellyDeviceSettings {
                    id: device.id.clone(),
                    name: device.name.clone(),
                    base_url: device.base_url.clone(),
                    password_configured: !device.password.is_empty(),
                    verify_tls: device.verify_tls,
                })
                .collect(),
        },
        tasmota: TasmotaIntegrationSettings {
            enabled: config.tasmota.enabled,
            poll_seconds: config.tasmota.poll_seconds,
            timeout_seconds: config.tasmota.timeout_seconds,
            devices: config
                .tasmota
                .devices
                .iter()
                .map(|device| TasmotaDeviceSettings {
                    id: device.id.clone(),
                    name: device.name.clone(),
                    base_url: device.base_url.clone(),
                    username: device.username.clone(),
                    password_configured: !device.password.is_empty(),
                    verify_tls: device.verify_tls,
                })
                .collect(),
        },
    }
}

fn zwave_keys_configured(config: &config::ZWaveConfig) -> bool {
    [
        &config.s2_access_control_key,
        &config.s2_authenticated_key,
        &config.s2_unauthenticated_key,
        &config.s0_legacy_key,
        &config.s2_lr_access_control_key,
        &config.s2_lr_authenticated_key,
    ]
    .into_iter()
    .all(|key| hex::decode(key).is_ok_and(|bytes| bytes.len() == 16))
}

pub(crate) async fn integration_settings(
    State(state): State<AppState>,
) -> Json<IntegrationSettings> {
    let config = state.config.load();
    Json(snapshot(&config, state.config_path.is_some()))
}

pub(crate) async fn update_integration_settings(
    State(state): State<AppState>,
    Json(input): Json<UpdateIntegrationSettingsInput>,
) -> Result<Json<IntegrationSettings>, (StatusCode, String)> {
    let _guard = state.config_write_lock.lock().await;
    let path = writable_config_path(&state)?;
    let mut next = (*state.config.load_full()).clone();
    apply_update(&mut next, input);
    let saved = save_config(next, path.clone()).await?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "integration configuration updated");
    Ok(Json(snapshot(&saved, true)))
}

fn writable_config_path(state: &AppState) -> Result<std::path::PathBuf, (StatusCode, String)> {
    state.config_path.as_ref().map(|path| path.as_ref().clone()).ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing integrations."
                .into(),
        )
    })
}

fn apply_update(config: &mut Config, input: UpdateIntegrationSettingsInput) {
    match input {
        UpdateIntegrationSettingsInput::Zigbee {
            enabled,
            transport,
            channel,
        } => {
            config.zigbee.enabled = enabled;
            config.zigbee.transport = transport.trim().to_owned();
            config.zigbee.channel = channel;
        }
        UpdateIntegrationSettingsInput::Bluetooth {
            enabled,
            adapter,
            active_scan,
        } => {
            config.bluetooth.enabled = enabled;
            config.bluetooth.adapter = adapter.trim().to_owned();
            config.bluetooth.active_scan = active_scan;
        }
        UpdateIntegrationSettingsInput::Matter {
            enabled,
            allow_test_roots,
            paa_roots,
            cd_roots,
            thread_dataset_hex,
            wifi_ssid,
            wifi_password,
        } => apply_matter(
            &mut config.matter,
            enabled,
            allow_test_roots,
            MatterSecrets {
                paa_roots,
                cd_roots,
                thread_dataset_hex,
                wifi_ssid,
                wifi_password,
            },
        ),
        UpdateIntegrationSettingsInput::Homekit {
            enabled,
            pairing_storage,
        } => {
            config.homekit.enabled = enabled;
            config.homekit.pairing_storage = pairing_storage.trim().to_owned();
        }
        UpdateIntegrationSettingsInput::Zwave {
            enabled,
            serial_port,
            driver_script,
            cache_dir,
        } => apply_zwave(
            &mut config.zwave,
            enabled,
            serial_port,
            driver_script,
            cache_dir,
        ),
        UpdateIntegrationSettingsInput::Shelly {
            enabled,
            poll_seconds,
            timeout_seconds,
            devices,
        } => apply_shelly(
            &mut config.shelly,
            enabled,
            poll_seconds,
            timeout_seconds,
            devices,
        ),
        UpdateIntegrationSettingsInput::Tasmota {
            enabled,
            poll_seconds,
            timeout_seconds,
            devices,
        } => apply_tasmota(
            &mut config.tasmota,
            enabled,
            poll_seconds,
            timeout_seconds,
            devices,
        ),
    }
}

fn apply_tasmota(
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
        .collect::<std::collections::HashMap<_, _>>();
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

fn apply_shelly(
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
        .collect::<std::collections::HashMap<_, _>>();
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

struct MatterSecrets {
    paa_roots: Option<String>,
    cd_roots: Option<String>,
    thread_dataset_hex: Option<String>,
    wifi_ssid: Option<String>,
    wifi_password: Option<String>,
}

fn apply_matter(
    config: &mut config::MatterConfig,
    enabled: bool,
    allow_test_roots: bool,
    secrets: MatterSecrets,
) {
    config.enabled = enabled;
    config.allow_test_roots = allow_test_roots;
    if let Some(value) = secrets.paa_roots {
        config.paa_roots = value.trim().to_owned();
    }
    if let Some(value) = secrets.cd_roots {
        config.cd_roots = value.trim().to_owned();
    }
    if let Some(value) = secrets.thread_dataset_hex {
        config.thread_dataset_hex = value.trim().to_owned();
    }
    if let Some(value) = secrets.wifi_ssid {
        config.wifi_ssid = value.trim().to_owned();
    }
    if let Some(value) = secrets.wifi_password {
        config.wifi_password = value;
    }
}

fn apply_zwave(
    config: &mut config::ZWaveConfig,
    enabled: bool,
    serial_port: String,
    driver_script: String,
    cache_dir: String,
) {
    config.enabled = enabled;
    config.serial_port = serial_port.trim().to_owned();
    config.driver_script = driver_script.trim().to_owned();
    config.cache_dir = cache_dir.trim().to_owned();
    if enabled && !zwave_keys_configured(config) {
        config.s2_access_control_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_unauthenticated_key = hex::encode(rand::random::<[u8; 16]>());
        config.s0_legacy_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_lr_access_control_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_lr_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
    }
}

async fn save_config(
    config: Config,
    path: std::path::PathBuf,
) -> Result<Config, (StatusCode, String)> {
    let save_path = path.clone();
    tokio::task::spawn_blocking(move || {
        config.save_path(&save_path)?;
        Ok::<Config, anyhow::Error>(config)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zwave_update_generates_complete_distinct_security_keys() {
        let mut config = Config::default();
        apply_zwave(
            &mut config.zwave,
            true,
            "/dev/ttyACM0".into(),
            "driver.mjs".into(),
            "cache".into(),
        );

        assert!(zwave_keys_configured(&config.zwave));
        let keys = [
            &config.zwave.s2_access_control_key,
            &config.zwave.s2_authenticated_key,
            &config.zwave.s2_unauthenticated_key,
            &config.zwave.s0_legacy_key,
            &config.zwave.s2_lr_access_control_key,
            &config.zwave.s2_lr_authenticated_key,
        ];
        assert_eq!(
            keys.into_iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            6
        );
    }

    #[test]
    fn shelly_update_preserves_omitted_passwords() {
        let mut config = config::ShellyConfig {
            devices: vec![config::ShellyDeviceConfig {
                id: "relay".into(),
                password: "secret".into(),
                ..config::ShellyDeviceConfig::default()
            }],
            ..config::ShellyConfig::default()
        };
        apply_shelly(
            &mut config,
            true,
            10,
            5,
            vec![ShellyDeviceSettingsInput {
                id: "relay".into(),
                name: "Relay".into(),
                base_url: "http://10.0.0.42/".into(),
                password: None,
                verify_tls: true,
            }],
        );
        assert_eq!(config.devices[0].password, "secret");
        assert_eq!(config.devices[0].base_url, "http://10.0.0.42");
    }

    #[test]
    fn tasmota_update_preserves_omitted_passwords() {
        let mut config = config::TasmotaConfig {
            devices: vec![config::TasmotaDeviceConfig {
                id: "plug".into(),
                password: "secret".into(),
                ..config::TasmotaDeviceConfig::default()
            }],
            ..config::TasmotaConfig::default()
        };
        apply_tasmota(
            &mut config,
            true,
            10,
            8,
            vec![TasmotaDeviceSettingsInput {
                id: "plug".into(),
                name: "Plug".into(),
                base_url: "http://10.0.0.50/".into(),
                username: "admin".into(),
                password: None,
                verify_tls: true,
            }],
        );
        assert_eq!(config.devices[0].password, "secret");
        assert_eq!(config.devices[0].base_url, "http://10.0.0.50");
    }
}

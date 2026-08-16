use crate::{
    Config, UpdateIntegrationSettingsInput, config, integration_settings_apple_tv,
    integration_settings_apply_devices, integration_settings_bosch_shc,
    integration_settings_doorbird, integration_settings_flo, integration_settings_gdacs,
    integration_settings_hue, integration_settings_ipp, integration_settings_lan,
    integration_settings_lifx, integration_settings_matter, integration_settings_nuki,
    integration_settings_onvif, integration_settings_rail, integration_settings_reolink,
    integration_settings_roborock, integration_settings_roku, integration_settings_rpi_power,
    integration_settings_samsung_tv, integration_settings_smartthings, integration_settings_snmp,
    integration_settings_sonos, integration_settings_switchbot, integration_settings_tahoma,
    integration_settings_tfl, integration_settings_thread, integration_settings_tp_link,
    integration_settings_tuya_cloud, integration_settings_usgs_earthquakes,
    integration_settings_wiz,
};

#[rustfmt::skip]
pub(crate) fn apply_update(config: &mut Config, input: UpdateIntegrationSettingsInput) {
    integration_settings_lan::apply(config, &input);
    match input {
        UpdateIntegrationSettingsInput::AppleTv { enabled, scan_seconds, search_seconds } => {
            integration_settings_apple_tv::apply(&mut config.apple_tv, integration_settings_apple_tv::AppleTvIntegrationSettings { enabled, scan_seconds, search_seconds });
        }
        UpdateIntegrationSettingsInput::Zigbee { enabled, transport, channel } => {
            apply_zigbee(&mut config.zigbee, enabled, transport, channel);
        }
        UpdateIntegrationSettingsInput::Bluetooth { enabled, adapter, active_scan } => {
            apply_bluetooth(&mut config.bluetooth, enabled, adapter, active_scan);
        }
        UpdateIntegrationSettingsInput::Matter { enabled, discovery_seconds, allow_test_roots, paa_roots, cd_roots, thread_dataset_hex, wifi_ssid, wifi_password } => {
            integration_settings_matter::apply(
                &mut config.matter,
                enabled,
                discovery_seconds,
                allow_test_roots,
                integration_settings_matter::MatterSecrets {
                    paa_roots,
                    cd_roots,
                    thread_dataset_hex,
                    wifi_ssid,
                    wifi_password,
                },
            );
        }
        UpdateIntegrationSettingsInput::Thread { enabled, scan_seconds, search_seconds } => {
            integration_settings_thread::apply(&mut config.thread, enabled, scan_seconds, search_seconds);
        }
        UpdateIntegrationSettingsInput::Homekit { enabled, pairing_storage } => {
            config.homekit.enabled = enabled;
            config.homekit.pairing_storage = pairing_storage.trim().to_owned();
        }
        UpdateIntegrationSettingsInput::Zwave { enabled, serial_port, driver_script, cache_dir } => {
            apply_zwave(
                &mut config.zwave,
                enabled,
                serial_port,
                driver_script,
                cache_dir,
            );
        }
        UpdateIntegrationSettingsInput::Shelly { enabled, poll_seconds, timeout_seconds, devices } => {
            integration_settings_apply_devices::apply_shelly(
                &mut config.shelly,
                enabled,
                poll_seconds,
                timeout_seconds,
                devices,
            );
        }
        UpdateIntegrationSettingsInput::Tasmota { enabled, poll_seconds, timeout_seconds, devices } => {
            integration_settings_apply_devices::apply_tasmota(
                &mut config.tasmota,
                enabled,
                poll_seconds,
                timeout_seconds,
                devices,
            );
        }
        UpdateIntegrationSettingsInput::Esphome { enabled, reconnect_seconds, connect_timeout_seconds, devices } => {
            integration_settings_apply_devices::apply_esphome(
                &mut config.esphome,
                enabled,
                reconnect_seconds,
                connect_timeout_seconds,
                devices,
            );
        }
        UpdateIntegrationSettingsInput::Wled { enabled, poll_seconds, reconnect_seconds, timeout_seconds, devices } => {
            integration_settings_apply_devices::apply_wled(&mut config.wled, enabled, poll_seconds, reconnect_seconds, timeout_seconds, devices);
        }
        UpdateIntegrationSettingsInput::Hue { enabled, poll_seconds, reconnect_seconds, timeout_seconds, bridges } => {
            integration_settings_hue::apply(&mut config.hue, enabled, poll_seconds, reconnect_seconds, timeout_seconds, bridges);
        }
        UpdateIntegrationSettingsInput::Wiz { enabled, discovery_enabled, scan_seconds, search_seconds, broadcast_address, poll_seconds, timeout_seconds, devices } => {
            integration_settings_wiz::apply(&mut config.wiz, integration_settings_wiz::Update { enabled, discovery_enabled, scan_seconds, search_seconds, broadcast_address, poll_seconds, timeout_seconds, devices });
        }
        UpdateIntegrationSettingsInput::Lifx { enabled, discovery_enabled, scan_seconds, search_seconds, broadcast_address, poll_seconds, timeout_seconds, transition_ms, devices } => {
            integration_settings_lifx::apply(&mut config.lifx, integration_settings_lifx::Update { enabled, discovery_enabled, scan_seconds, search_seconds, broadcast_address, poll_seconds, timeout_seconds, transition_ms, devices });
        }
        UpdateIntegrationSettingsInput::GoogleCast { .. } => {}
        UpdateIntegrationSettingsInput::Ipp { enabled, discovery_seconds, search_seconds, timeout_seconds, verify_tls } => {
            integration_settings_ipp::apply(&mut config.ipp, enabled, discovery_seconds, search_seconds, timeout_seconds, verify_tls);
        }
        UpdateIntegrationSettingsInput::RpiPower { enabled, poll_seconds } => {
            integration_settings_rpi_power::apply(&mut config.rpi_power, enabled, poll_seconds);
        }
        UpdateIntegrationSettingsInput::Roku { enabled, scan_seconds, search_seconds, timeout_seconds } => {
            integration_settings_roku::apply(&mut config.roku, enabled, scan_seconds, search_seconds, timeout_seconds);
        }
        UpdateIntegrationSettingsInput::Psn { enabled, npsso, poll_seconds, timeout_seconds } => {
            crate::integration_settings_models::psn::apply(&mut config.psn, enabled, npsso, poll_seconds, timeout_seconds);
        }
        UpdateIntegrationSettingsInput::SamsungTv { enabled, discovery_enabled, scan_seconds, search_seconds, timeout_seconds, token_storage, devices } => {
            integration_settings_samsung_tv::apply(&mut config.samsung_tv, integration_settings_samsung_tv::Update { enabled, discovery_enabled, scan_seconds, search_seconds, timeout_seconds, token_storage, devices });
        }
        UpdateIntegrationSettingsInput::Upnp { .. } => {}
        UpdateIntegrationSettingsInput::Onvif { enabled, discovery_enabled, scan_seconds, search_seconds, poll_seconds, event_pull_seconds, subscription_seconds, timeout_seconds, ffmpeg_path, cameras } => {
            integration_settings_onvif::apply(&mut config.onvif, integration_settings_onvif::Update { enabled, discovery_enabled, scan_seconds, search_seconds, poll_seconds, event_pull_seconds, subscription_seconds, timeout_seconds, ffmpeg_path, cameras });
        }
        UpdateIntegrationSettingsInput::Sonos { enabled, scan_seconds, search_seconds, poll_seconds, timeout_seconds } => {
            integration_settings_sonos::apply(&mut config.sonos, integration_settings_sonos::SonosIntegrationSettings { enabled, scan_seconds, search_seconds, poll_seconds, timeout_seconds });
        }
        UpdateIntegrationSettingsInput::Snmp { enabled, poll_seconds, timeout_seconds, devices } => {
            integration_settings_snmp::apply(&mut config.snmp, enabled, poll_seconds, timeout_seconds, devices);
        }
        UpdateIntegrationSettingsInput::Gdacs { enabled, poll_seconds, minimum_alert_level } => {
            integration_settings_gdacs::apply(&mut config.gdacs, enabled, poll_seconds, minimum_alert_level);
        }
        UpdateIntegrationSettingsInput::Github { enabled, owner, repository, token, poll_seconds } => crate::integration_settings_github::apply(&mut config.github, enabled, owner, repository, token, poll_seconds),
        UpdateIntegrationSettingsInput::Smartthings { enabled, access_token, poll_seconds, timeout_seconds } => integration_settings_smartthings::apply(&mut config.smartthings, enabled, access_token, poll_seconds, timeout_seconds),
        UpdateIntegrationSettingsInput::Switchbot { enabled, token, secret, poll_seconds, timeout_seconds } => integration_settings_switchbot::apply(&mut config.switchbot, enabled, token, secret, poll_seconds, timeout_seconds),
        UpdateIntegrationSettingsInput::Tahoma { enabled, host, token, verify_tls, poll_seconds, timeout_seconds } => integration_settings_tahoma::apply(&mut config.tahoma, enabled, host, token, verify_tls, poll_seconds, timeout_seconds),
        UpdateIntegrationSettingsInput::Flo { enabled, username, password, poll_seconds, timeout_seconds } => integration_settings_flo::apply(&mut config.flo, enabled, username, password, poll_seconds, timeout_seconds),
        UpdateIntegrationSettingsInput::Doorbird { enabled, poll_seconds, timeout_seconds, devices } => integration_settings_doorbird::apply(&mut config.doorbird, enabled, poll_seconds, timeout_seconds, devices),
        UpdateIntegrationSettingsInput::Tuya { enabled, region, access_id, access_secret, user_id, poll_seconds, timeout_seconds } => integration_settings_tuya_cloud::apply(&mut config.tuya, integration_settings_tuya_cloud::Update { enabled, region, access_id, access_secret, user_id, poll_seconds, timeout_seconds }),
        UpdateIntegrationSettingsInput::SmartLife { enabled, region, access_id, access_secret, user_id, poll_seconds, timeout_seconds } => integration_settings_tuya_cloud::apply(&mut config.smart_life, integration_settings_tuya_cloud::Update { enabled, region, access_id, access_secret, user_id, poll_seconds, timeout_seconds }),
        UpdateIntegrationSettingsInput::TpLink { enabled, discovery_enabled, scan_seconds, search_seconds, poll_seconds, timeout_seconds, devices } => integration_settings_tp_link::apply(&mut config.tp_link, integration_settings_tp_link::Update { enabled, discovery_enabled, scan_seconds, search_seconds, poll_seconds, timeout_seconds, devices }),
        UpdateIntegrationSettingsInput::Reolink { enabled, poll_seconds, timeout_seconds, cameras } => integration_settings_reolink::apply(&mut config.reolink, enabled, poll_seconds, timeout_seconds, cameras),
        UpdateIntegrationSettingsInput::Roborock { enabled, poll_seconds, timeout_seconds, disconnect } => integration_settings_roborock::apply(&mut config.roborock, enabled, poll_seconds, timeout_seconds, disconnect),
        UpdateIntegrationSettingsInput::Ring { enabled, poll_seconds, timeout_seconds, disconnect } => crate::integration_settings_ring::apply(&mut config.ring, enabled, poll_seconds, timeout_seconds, disconnect),
        UpdateIntegrationSettingsInput::Nest { enabled, project_id, client_id, client_secret, redirect_uri, subscription_name, poll_seconds, event_poll_seconds, timeout_seconds, disconnect } => crate::integration_settings_nest::apply(&mut config.nest, enabled, project_id, client_id, client_secret, redirect_uri, subscription_name, poll_seconds, event_poll_seconds, timeout_seconds, disconnect),
        UpdateIntegrationSettingsInput::Netatmo { enabled, client_id, client_secret, redirect_uri, scopes, webhook_url, webhook_secret, poll_seconds, event_poll_seconds, timeout_seconds, disconnect } => crate::integration_settings_netatmo::apply(&mut config.netatmo, enabled, client_id, client_secret, redirect_uri, scopes, webhook_url, webhook_secret, poll_seconds, event_poll_seconds, timeout_seconds, disconnect),
        UpdateIntegrationSettingsInput::Nuki { enabled, poll_seconds, timeout_seconds, bridges } => integration_settings_nuki::apply(&mut config.nuki, enabled, poll_seconds, timeout_seconds, bridges),
        UpdateIntegrationSettingsInput::BoschShc { enabled, poll_seconds, timeout_seconds, long_poll_seconds, controllers } => integration_settings_bosch_shc::apply(&mut config.bosch_shc, enabled, poll_seconds, timeout_seconds, long_poll_seconds, controllers),
        UpdateIntegrationSettingsInput::August { enabled, client_id, client_secret, redirect_uri, poll_seconds, timeout_seconds, disconnect } => crate::integration_settings_yalexs::apply(&mut config.august, enabled, client_id, client_secret, redirect_uri, poll_seconds, timeout_seconds, disconnect),
        UpdateIntegrationSettingsInput::Yale { enabled, client_id, client_secret, redirect_uri, poll_seconds, timeout_seconds, disconnect } => crate::integration_settings_yalexs::apply(&mut config.yale, enabled, client_id, client_secret, redirect_uri, poll_seconds, timeout_seconds, disconnect),
        UpdateIntegrationSettingsInput::Tfl { enabled, app_key, line_ids, poll_seconds } => integration_settings_tfl::apply(&mut config.tfl, enabled, app_key, line_ids, poll_seconds),
        UpdateIntegrationSettingsInput::Rail { eurostar_enabled, sncf_enabled, poll_seconds, static_refresh_hours } => integration_settings_rail::apply(&mut config.rail, eurostar_enabled, sncf_enabled, poll_seconds, static_refresh_hours),
        UpdateIntegrationSettingsInput::UsgsEarthquakes { enabled, poll_seconds } => {
            integration_settings_usgs_earthquakes::apply(&mut config.usgs_earthquakes, enabled, poll_seconds);
        }
    }
}

fn apply_zigbee(config: &mut config::ZigbeeConfig, enabled: bool, transport: String, channel: u8) {
    config.enabled = enabled;
    config.transport = transport.trim().to_owned();
    config.channel = channel;
}

fn apply_bluetooth(
    config: &mut config::BluetoothConfig,
    enabled: bool,
    adapter: String,
    active_scan: bool,
) {
    config.enabled = enabled;
    config.adapter = adapter.trim().to_owned();
    config.active_scan = active_scan;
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
    if enabled && !crate::integration_settings_snapshot::zwave_keys_configured(config) {
        config.s2_access_control_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_unauthenticated_key = hex::encode(rand::random::<[u8; 16]>());
        config.s0_legacy_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_lr_access_control_key = hex::encode(rand::random::<[u8; 16]>());
        config.s2_lr_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        EspHomeDeviceSettingsInput, ShellyDeviceSettingsInput, TasmotaDeviceSettingsInput,
        WledDeviceSettingsInput,
    };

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
        assert!(crate::integration_settings_snapshot::zwave_keys_configured(
            &config.zwave
        ));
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
        integration_settings_apply_devices::apply_shelly(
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
        integration_settings_apply_devices::apply_tasmota(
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

    #[test]
    fn esphome_update_preserves_omitted_encryption_keys() {
        let mut config = config::EspHomeConfig {
            devices: vec![config::EspHomeDeviceConfig {
                id: "node".into(),
                encryption_key: "secret-key".into(),
                ..config::EspHomeDeviceConfig::default()
            }],
            ..config::EspHomeConfig::default()
        };
        integration_settings_apply_devices::apply_esphome(
            &mut config,
            true,
            5,
            10,
            vec![EspHomeDeviceSettingsInput {
                id: "node".into(),
                name: "Laundry air".into(),
                host: "laundry-air.local".into(),
                port: 6053,
                encryption_key: None,
            }],
        );
        assert_eq!(config.devices[0].encryption_key, "secret-key");
        assert_eq!(config.devices[0].host, "laundry-air.local");
    }

    #[test]
    fn wled_update_normalises_root_urls() {
        let mut config = config::WledConfig::default();
        integration_settings_apply_devices::apply_wled(
            &mut config,
            true,
            30,
            5,
            8,
            vec![WledDeviceSettingsInput {
                id: " tv ".into(),
                name: " TV backlight ".into(),
                base_url: "http://wled-tv.local/".into(),
                verify_tls: true,
            }],
        );
        assert_eq!(config.devices[0].id, "tv");
        assert_eq!(config.devices[0].base_url, "http://wled-tv.local");
    }
}

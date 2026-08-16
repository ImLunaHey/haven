use crate::*;

pub(crate) fn snapshot(config: &Config, config_writable: bool) -> IntegrationSettings {
    IntegrationSettings {
        config_writable,
        apple_tv: crate::integration_settings_apple_tv::snapshot(&config.apple_tv),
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
        matter: crate::integration_settings_matter::snapshot(&config.matter),
        thread: crate::integration_settings_thread::snapshot(&config.thread),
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
        shelly: shelly_snapshot(&config.shelly),
        tasmota: tasmota_snapshot(&config.tasmota),
        esphome: esphome_snapshot(&config.esphome),
        wled: wled_snapshot(&config.wled),
        hue: hue_snapshot(&config.hue),
        wiz: wiz_snapshot(&config.wiz),
        lifx: lifx_snapshot(&config.lifx),
        google_cast: GoogleCastIntegrationSettings {
            enabled: config.google_cast.enabled,
            scan_seconds: config.google_cast.scan_seconds,
            search_seconds: config.google_cast.search_seconds,
        },
        ipp: IppIntegrationSettings {
            enabled: config.ipp.enabled,
            discovery_seconds: config.ipp.discovery_seconds,
            search_seconds: config.ipp.search_seconds,
            timeout_seconds: config.ipp.timeout_seconds,
            verify_tls: config.ipp.verify_tls,
        },
        rpi_power: RpiPowerIntegrationSettings {
            enabled: config.rpi_power.enabled,
            poll_seconds: config.rpi_power.poll_seconds,
        },
        roku: RokuIntegrationSettings {
            enabled: config.roku.enabled,
            scan_seconds: config.roku.scan_seconds,
            search_seconds: config.roku.search_seconds,
            timeout_seconds: config.roku.timeout_seconds,
        },
        psn: crate::integration_settings_models::psn::snapshot(&config.psn),
        samsung_tv: crate::integration_settings_samsung_tv::snapshot(&config.samsung_tv),
        upnp: UpnpIntegrationSettings {
            enabled: config.upnp.enabled,
            scan_seconds: config.upnp.scan_seconds,
            search_seconds: config.upnp.search_seconds,
            timeout_seconds: config.upnp.timeout_seconds,
        },
        onvif: crate::integration_settings_onvif::snapshot(&config.onvif),
        sonos: crate::integration_settings_sonos::snapshot(&config.sonos),
        snmp: crate::integration_settings_snmp::snapshot(&config.snmp),
        gdacs: crate::integration_settings_gdacs::snapshot(&config.gdacs),
        github: crate::integration_settings_github::snapshot(&config.github),
        smartthings: crate::integration_settings_smartthings::snapshot(&config.smartthings),
        switchbot: crate::integration_settings_switchbot::snapshot(&config.switchbot),
        tahoma: crate::integration_settings_tahoma::snapshot(&config.tahoma),
        flo: crate::integration_settings_flo::snapshot(&config.flo),
        doorbird: crate::integration_settings_doorbird::snapshot(&config.doorbird),
        tuya: crate::integration_settings_tuya_cloud::snapshot(&config.tuya),
        smart_life: crate::integration_settings_tuya_cloud::snapshot(&config.smart_life),
        tp_link: crate::integration_settings_tp_link::snapshot(&config.tp_link),
        reolink: crate::integration_settings_reolink::snapshot(&config.reolink),
        roborock: crate::integration_settings_roborock::snapshot(&config.roborock),
        ring: crate::integration_settings_ring::snapshot(&config.ring),
        nest: crate::integration_settings_nest::snapshot(&config.nest),
        netatmo: crate::integration_settings_netatmo::snapshot(&config.netatmo),
        nuki: crate::integration_settings_nuki::snapshot(&config.nuki),
        bosch_shc: crate::integration_settings_bosch_shc::snapshot(&config.bosch_shc),
        august: crate::integration_settings_yalexs::snapshot(&config.august),
        yale: crate::integration_settings_yalexs::snapshot(&config.yale),
        tfl: crate::integration_settings_tfl::snapshot(&config.tfl),
        rail: crate::integration_settings_rail::snapshot(&config.rail),
        usgs_earthquakes: crate::integration_settings_usgs_earthquakes::snapshot(
            &config.usgs_earthquakes,
        ),
    }
}

fn shelly_snapshot(config: &config::ShellyConfig) -> ShellyIntegrationSettings {
    ShellyIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        devices: config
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
    }
}

fn tasmota_snapshot(config: &config::TasmotaConfig) -> TasmotaIntegrationSettings {
    TasmotaIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        devices: config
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
    }
}

fn esphome_snapshot(config: &config::EspHomeConfig) -> EspHomeIntegrationSettings {
    EspHomeIntegrationSettings {
        enabled: config.enabled,
        reconnect_seconds: config.reconnect_seconds,
        connect_timeout_seconds: config.connect_timeout_seconds,
        devices: config
            .devices
            .iter()
            .map(|device| EspHomeDeviceSettings {
                id: device.id.clone(),
                name: device.name.clone(),
                host: device.host.clone(),
                port: device.port,
                encryption_key_configured: !device.encryption_key.is_empty(),
            })
            .collect(),
    }
}

fn wled_snapshot(config: &config::WledConfig) -> WledIntegrationSettings {
    WledIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        reconnect_seconds: config.reconnect_seconds,
        timeout_seconds: config.timeout_seconds,
        devices: config
            .devices
            .iter()
            .map(|device| WledDeviceSettings {
                id: device.id.clone(),
                name: device.name.clone(),
                base_url: device.base_url.clone(),
                verify_tls: device.verify_tls,
            })
            .collect(),
    }
}

fn hue_snapshot(config: &config::HueConfig) -> HueIntegrationSettings {
    HueIntegrationSettings {
        enabled: config.enabled,
        poll_seconds: config.poll_seconds,
        reconnect_seconds: config.reconnect_seconds,
        timeout_seconds: config.timeout_seconds,
        bridges: config
            .bridges
            .iter()
            .map(|bridge| HueBridgeSettings {
                id: bridge.id.clone(),
                name: bridge.name.clone(),
                base_url: bridge.base_url.clone(),
                app_key_configured: !bridge.app_key.is_empty(),
                client_key_configured: !bridge.client_key.is_empty(),
                verify_tls: bridge.verify_tls,
            })
            .collect(),
    }
}

fn wiz_snapshot(config: &config::WizConfig) -> WizIntegrationSettings {
    WizIntegrationSettings {
        enabled: config.enabled,
        discovery_enabled: config.discovery_enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        broadcast_address: config.broadcast_address.to_string(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        devices: config
            .devices
            .iter()
            .map(|device| WizDeviceSettings {
                id: device.id.clone(),
                name: device.name.clone(),
                host: device.host.clone(),
                port: device.port,
            })
            .collect(),
    }
}

fn lifx_snapshot(config: &config::LifxConfig) -> LifxIntegrationSettings {
    LifxIntegrationSettings {
        enabled: config.enabled,
        discovery_enabled: config.discovery_enabled,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        broadcast_address: config.broadcast_address.to_string(),
        poll_seconds: config.poll_seconds,
        timeout_seconds: config.timeout_seconds,
        transition_ms: config.transition_ms,
        devices: config
            .devices
            .iter()
            .map(|device| LifxDeviceSettings {
                id: device.id.clone(),
                name: device.name.clone(),
                host: device.host.clone(),
                port: device.port,
                target: device.target.clone(),
                relay_count: device.relay_count,
            })
            .collect(),
    }
}

pub(crate) fn zwave_keys_configured(config: &config::ZWaveConfig) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_exposes_esphome_encryption_keys() {
        let mut config = Config::default();
        config.esphome.devices.push(config::EspHomeDeviceConfig {
            id: "node".into(),
            name: "Node".into(),
            host: "node.local".into(),
            encryption_key: "secret".into(),
            ..config::EspHomeDeviceConfig::default()
        });
        let settings = snapshot(&config, true);
        assert!(settings.esphome.devices[0].encryption_key_configured);
    }
}

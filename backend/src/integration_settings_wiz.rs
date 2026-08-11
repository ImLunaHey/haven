use crate::{WizDeviceSettingsInput, config};

pub(crate) struct Update {
    pub enabled: bool,
    pub discovery_enabled: bool,
    pub scan_seconds: u64,
    pub search_seconds: u64,
    pub broadcast_address: String,
    pub poll_seconds: u64,
    pub timeout_seconds: u64,
    pub devices: Vec<WizDeviceSettingsInput>,
}

pub(crate) fn apply(config: &mut config::WizConfig, update: Update) {
    config.enabled = update.enabled;
    config.discovery_enabled = update.discovery_enabled;
    config.scan_seconds = update.scan_seconds;
    config.search_seconds = update.search_seconds;
    if let Ok(address) = update.broadcast_address.trim().parse() {
        config.broadcast_address = address;
    }
    config.poll_seconds = update.poll_seconds;
    config.timeout_seconds = update.timeout_seconds;
    config.devices = update
        .devices
        .into_iter()
        .map(|device| config::WizDeviceConfig {
            id: device.id.trim().into(),
            name: device.name.trim().into(),
            host: device.host.trim().into(),
            port: device.port,
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_normalises_device_identity() {
        let mut config = config::WizConfig::default();
        apply(
            &mut config,
            Update {
                enabled: true,
                discovery_enabled: true,
                scan_seconds: 60,
                search_seconds: 3,
                broadcast_address: "192.168.1.255".into(),
                poll_seconds: 5,
                timeout_seconds: 3,
                devices: vec![WizDeviceSettingsInput {
                    id: " lamp ".into(),
                    name: " Floor lamp ".into(),
                    host: " 10.0.0.60 ".into(),
                    port: 38_899,
                }],
            },
        );
        assert_eq!(config.devices[0].id, "lamp");
        assert_eq!(config.devices[0].host, "10.0.0.60");
        assert_eq!(config.broadcast_address.to_string(), "192.168.1.255");
    }
}

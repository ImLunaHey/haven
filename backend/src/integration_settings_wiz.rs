use crate::{WizDeviceSettingsInput, config};

pub(crate) fn apply(
    config: &mut config::WizConfig,
    enabled: bool,
    poll_seconds: u64,
    timeout_seconds: u64,
    devices: Vec<WizDeviceSettingsInput>,
) {
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.timeout_seconds = timeout_seconds;
    config.devices = devices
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
            true,
            5,
            3,
            vec![WizDeviceSettingsInput {
                id: " lamp ".into(),
                name: " Floor lamp ".into(),
                host: " 10.0.0.60 ".into(),
                port: 38_899,
            }],
        );
        assert_eq!(config.devices[0].id, "lamp");
        assert_eq!(config.devices[0].host, "10.0.0.60");
    }
}

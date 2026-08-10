use crate::domain::CapabilityKind;

/// Maps standard Zigbee Cluster Library attributes without an MQTT bridge.
pub fn capability(cluster: u16, attribute: u16) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0403, 0x0000) => Some(CapabilityKind::Pressure),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
        (0x0400, 0x0000) => Some(CapabilityKind::Illuminance),
        (0x0001, 0x0021) => Some(CapabilityKind::Battery),
        (0x0006, 0x0000) => Some(CapabilityKind::Switch),
        (0x0008, 0x0000) => Some(CapabilityKind::Brightness),
        (0x0300, 0x0007) => Some(CapabilityKind::ColorTemperature),
        (0x0500, 0x0002) => Some(CapabilityKind::Contact),
        (0x0702, 0x0000) => Some(CapabilityKind::Energy),
        (0x0B04, 0x0505) => Some(CapabilityKind::Voltage),
        (0x0B04, 0x0508) => Some(CapabilityKind::Current),
        (0x0B04, 0x050B) => Some(CapabilityKind::Power),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_standard_sensor_and_control_attributes() {
        assert_eq!(
            capability(0x0402, 0x0000),
            Some(CapabilityKind::Temperature)
        );
        assert_eq!(
            capability(0x0300, 0x0007),
            Some(CapabilityKind::ColorTemperature)
        );
        assert_eq!(capability(0x0B04, 0x050B), Some(CapabilityKind::Power));
    }

    #[test]
    fn ignores_unknown_attributes() {
        assert_eq!(capability(0xffff, 0xffff), None);
    }
}

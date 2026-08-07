//! Native protocol boundary. Adapters own protocol details and emit only core capabilities.
use crate::domain::CapabilityKind;

#[derive(Debug, Clone, PartialEq)]
pub enum NativeProtocol {
    Zigbee,
    Matter,
    Bluetooth,
    Mqtt,
}

#[derive(Debug, Clone)]
pub struct CapabilityObservation {
    pub protocol: NativeProtocol,
    pub address: String,
    pub endpoint: String,
    pub kind: CapabilityKind,
    pub unit: Option<String>,
    pub numeric_value: Option<f64>,
    pub boolean_value: Option<bool>,
    pub text_value: Option<String>,
}

pub trait IntegrationAdapter: Send + Sync {
    fn name(&self) -> &'static str;
    fn protocol(&self) -> NativeProtocol;
}

/// Maps standard Zigbee Cluster Library attributes without an MQTT bridge.
pub fn zigbee_cluster_capability(cluster: u16, attribute: u16) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0403, 0x0000) => Some(CapabilityKind::Pressure),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
        (0x0400, 0x0000) => Some(CapabilityKind::Illuminance),
        (0x0001, 0x0021) => Some(CapabilityKind::Battery),
        (0x0006, 0x0000) => Some(CapabilityKind::Switch),
        (0x0008, 0x0000) => Some(CapabilityKind::Brightness),
        (0x0500, 0x0002) => Some(CapabilityKind::Contact),
        (0x0702, 0x0000) => Some(CapabilityKind::Energy),
        (0x0B04, 0x0505) => Some(CapabilityKind::Voltage),
        (0x0B04, 0x0508) => Some(CapabilityKind::Current),
        (0x0B04, 0x050B) => Some(CapabilityKind::Power),
        _ => None,
    }
}

/// Maps Matter clusters to the same protocol-independent capability model.
pub fn matter_cluster_capability(cluster: u32, attribute: u32) -> Option<CapabilityKind> {
    match (cluster, attribute) {
        (0x0402, 0x0000) => Some(CapabilityKind::Temperature),
        (0x0405, 0x0000) => Some(CapabilityKind::Humidity),
        (0x0406, 0x0000) => Some(CapabilityKind::Occupancy),
        (0x0400, 0x0000) => Some(CapabilityKind::Illuminance),
        (0x0006, 0x0000) => Some(CapabilityKind::Switch),
        (0x0008, 0x0000) => Some(CapabilityKind::Brightness),
        (0x002F, 0x0000) => Some(CapabilityKind::Power),
        (0x0091, 0x0000) => Some(CapabilityKind::Energy),
        _ => None,
    }
}

/// Maps BTHome v2 object identifiers received directly from BLE advertisements.
pub fn bthome_object_capability(object_id: u8) -> Option<CapabilityKind> {
    match object_id {
        0x01 => Some(CapabilityKind::Battery),
        0x02 | 0x45 => Some(CapabilityKind::Temperature),
        0x03 | 0x2E => Some(CapabilityKind::Humidity),
        0x05 => Some(CapabilityKind::Illuminance),
        0x0C => Some(CapabilityKind::Voltage),
        0x10 => Some(CapabilityKind::Power),
        0x12 => Some(CapabilityKind::CarbonDioxide),
        0x13 => Some(CapabilityKind::VolatileOrganicCompoundsParts),
        0x14 => Some(CapabilityKind::Moisture),
        0x15 => Some(CapabilityKind::MoistureDetected),
        0x21 => Some(CapabilityKind::Motion),
        0x2D => Some(CapabilityKind::Contact),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_protocols_normalise_to_core_capabilities() {
        assert!(matches!(
            zigbee_cluster_capability(0x0402, 0),
            Some(CapabilityKind::Temperature)
        ));
        assert!(matches!(
            matter_cluster_capability(0x0406, 0),
            Some(CapabilityKind::Occupancy)
        ));
        assert!(matches!(
            bthome_object_capability(0x12),
            Some(CapabilityKind::CarbonDioxide)
        ));
    }
}

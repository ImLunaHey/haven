use super::product_registry::{self, ProductFeatures};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Result, ensure};

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceProfile {
    pub vendor_id: u32,
    pub product_id: u32,
    pub vendor_name: String,
    pub product_name: String,
    pub firmware: Option<(u16, u16)>,
    pub features: ProductFeatures,
    pub signal_dbm: Option<f64>,
    pub uptime_seconds: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Version {
    vendor_id: u32,
    product_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Firmware {
    major: u16,
    minor: u16,
}

impl Version {
    pub(super) fn decode(payload: &[u8]) -> Result<Self> {
        ensure!(payload.len() >= 8, "LIFX version state was truncated");
        Ok(Self {
            vendor_id: read_u32(payload, 0),
            product_id: read_u32(payload, 4),
        })
    }
}

impl Firmware {
    pub(super) fn decode(payload: &[u8]) -> Result<Self> {
        ensure!(payload.len() >= 20, "LIFX firmware state was truncated");
        Ok(Self {
            minor: read_u16(payload, 16),
            major: read_u16(payload, 18),
        })
    }
}

impl DeviceProfile {
    pub(super) fn resolve(
        version: Version,
        firmware: Option<Firmware>,
        signal: Option<f32>,
        uptime_nanoseconds: Option<u64>,
    ) -> Result<Self> {
        let firmware = firmware.map(|firmware| (firmware.major, firmware.minor));
        let product = product_registry::lookup(version.vendor_id, version.product_id, firmware)?;
        Ok(Self {
            vendor_id: version.vendor_id,
            product_id: version.product_id,
            vendor_name: product.as_ref().map_or_else(
                || format!("Vendor {}", version.vendor_id),
                |value| value.vendor_name.clone(),
            ),
            product_name: product.as_ref().map_or_else(
                || format!("Product {}", version.product_id),
                |value| value.product_name.clone(),
            ),
            firmware,
            features: product.map_or_else(ProductFeatures::default, |value| value.features),
            signal_dbm: signal.and_then(signal_dbm),
            uptime_seconds: uptime_nanoseconds.map(|value| value as f64 / 1_000_000_000.0),
        })
    }

    pub(super) fn observations(&self) -> Vec<ObservedCapability> {
        let mut values = Vec::new();
        if let Some((major, minor)) = self.firmware {
            values.push(observation(
                "Firmware",
                CapabilityKind::UpdateVersion,
                CapabilityValue::Text(format!("{major}.{minor}")),
                None,
            ));
        }
        if let Some(signal) = self.signal_dbm {
            values.push(observation(
                "Wi-Fi signal",
                CapabilityKind::SignalStrength,
                CapabilityValue::Number(signal),
                Some("dBm"),
            ));
        }
        if let Some(uptime) = self.uptime_seconds {
            values.push(observation(
                "Device uptime",
                CapabilityKind::Uptime,
                CapabilityValue::Number(uptime),
                Some("s"),
            ));
        }
        values
    }
}

pub(super) fn decode_signal(payload: &[u8]) -> Result<f32> {
    ensure!(payload.len() >= 4, "LIFX Wi-Fi state was truncated");
    Ok(f32::from_le_bytes(payload[0..4].try_into()?))
}

pub(super) fn decode_uptime(payload: &[u8]) -> Result<u64> {
    ensure!(payload.len() >= 16, "LIFX device info was truncated");
    Ok(u64::from_le_bytes(payload[8..16].try_into()?))
}

fn signal_dbm(signal: f32) -> Option<f64> {
    if !signal.is_finite() || signal == 0.0 {
        return None;
    }
    let value = if signal < 0.0 {
        f64::from(signal)
    } else {
        10.0 * f64::from(signal).log10()
    };
    value.is_finite().then_some(value.round())
}

fn observation(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable: false,
        options: Vec::new(),
    }
}

fn read_u16(payload: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([payload[offset], payload[offset + 1]])
}

fn read_u32(payload: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(
        payload[offset..offset + 4]
            .try_into()
            .expect("bounded slice"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_registry_identity_firmware_and_diagnostics() {
        let profile = DeviceProfile::resolve(
            Version {
                vendor_id: 1,
                product_id: 90,
            },
            Some(Firmware {
                major: 3,
                minor: 90,
            }),
            Some(0.000_000_1),
            Some(3_600_000_000_000),
        )
        .expect("profile");
        assert_eq!(profile.vendor_name, "LIFX");
        assert_eq!(profile.product_name, "LIFX Clean A19 1100lm");
        assert!(profile.features.hev);
        assert_eq!(profile.signal_dbm, Some(-70.0));
        assert_eq!(profile.uptime_seconds, Some(3_600.0));
        assert_eq!(profile.observations().len(), 3);
    }

    #[test]
    fn decoders_reject_truncated_device_packets() {
        assert!(Version::decode(&[0; 7]).is_err());
        assert!(Firmware::decode(&[0; 19]).is_err());
        assert!(decode_signal(&[0; 3]).is_err());
        assert!(decode_uptime(&[0; 15]).is_err());
    }
}

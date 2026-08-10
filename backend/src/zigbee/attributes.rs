use apis_saltans_hw::core::types::Type;
use tokio::sync::mpsc;

use super::{ObservationBatch, RuntimeEvent, ZigbeeService, quirks::ZigbeeQuirk};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) async fn handle_report(
    indication: apis_saltans_hw::aps::apsde::DataIndication<
        apis_saltans_zcl::Frame<apis_saltans_zcl::Cluster>,
        (),
        (),
    >,
    service: &ZigbeeService,
    runtime: &mpsc::UnboundedSender<RuntimeEvent>,
) {
    use apis_saltans_hw::aps::apsde::Source;
    use apis_saltans_zcl::{Cluster, global};

    let cluster = indication.metadata().cluster_id();
    // EZSP exposes this field as link quality, not RSSI. Do not present a
    // positive LQI value as dBm in the protocol-independent UI.
    let rssi = None;
    let source = indication.metadata().source();
    let target = {
        let targets = service.targets.read().await;
        targets.iter().find_map(|(platform_address, target)| {
            let matches = match source {
                Source::Network { address, .. } => {
                    target.address.short_id().as_u16() == address.as_u16()
                }
                Source::Extended { address, .. } | Source::ExtendedWithoutEndpoint(address) => {
                    target.address.ieee_address() == address
                }
            };
            matches.then(|| (platform_address.clone(), target.quirk))
        })
    };
    let Some((address, quirk)) = target else {
        tracing::debug!(
            ?source,
            cluster,
            "ignored a report from an unknown Zigbee device"
        );
        return;
    };
    let Cluster::Global(global::Command::ReportAttributes(report)) =
        indication.into_parts().1.into_payload()
    else {
        return;
    };
    let decoded = report
        .into_reports()
        .into_vec()
        .into_iter()
        .filter_map(|report| {
            let (attribute, value) = report.into_parts();
            decode_with_quirk(cluster, attribute, &value, quirk)
        })
        .collect::<Vec<_>>();
    if decoded.is_empty() {
        return;
    }
    service.record_report().await;
    if runtime
        .send(RuntimeEvent::Observations(ObservationBatch {
            address,
            rssi,
            observations: decoded,
        }))
        .is_err()
    {
        tracing::warn!("Zigbee observation pipeline stopped");
    }
}

pub(super) fn decode_with_quirk(
    cluster: u16,
    attribute: u16,
    data: &Type,
    quirk: Option<ZigbeeQuirk>,
) -> Option<ObservedCapability> {
    if cluster == 0x0001 && attribute == 0x0020 && quirk == Some(ZigbeeQuirk::Aqara) {
        return aqara_battery(data);
    }
    decode(cluster, attribute, data)
}

fn aqara_battery(data: &Type) -> Option<ObservedCapability> {
    let voltage = unsigned_value(data)? / 10.0;
    let percentage = ((voltage - 2.7) / 0.3 * 100.0).clamp(0.0, 100.0);
    Some(observation(
        CapabilityKind::Battery,
        CapabilityValue::Number(percentage.round()),
        Some("%"),
        false,
    ))
}

fn decode(cluster: u16, attribute: u16, data: &Type) -> Option<ObservedCapability> {
    let kind = crate::integrations::zigbee_cluster_capability(cluster, attribute)?;
    let (value, unit, writable) = decoded_value(&kind, data)?;
    Some(observation(kind, value, unit, writable))
}

fn decoded_value(
    kind: &CapabilityKind,
    data: &Type,
) -> Option<(CapabilityValue, Option<&'static str>, bool)> {
    Some(match kind {
        CapabilityKind::Temperature => (
            CapabilityValue::Number(signed_value(data)? / 100.0),
            Some("°C"),
            false,
        ),
        CapabilityKind::Pressure => (
            CapabilityValue::Number(signed_value(data)?),
            Some("hPa"),
            false,
        ),
        CapabilityKind::Humidity => (
            CapabilityValue::Number(unsigned_value(data)? / 100.0),
            Some("%"),
            false,
        ),
        CapabilityKind::Illuminance => (
            CapabilityValue::Number(illuminance_lux(unsigned_value(data)?)),
            Some("lx"),
            false,
        ),
        CapabilityKind::Battery => (
            CapabilityValue::Number(unsigned_value(data)? / 2.0),
            Some("%"),
            false,
        ),
        CapabilityKind::Switch => (CapabilityValue::Boolean(boolean_value(data)?), None, true),
        CapabilityKind::Brightness => (
            CapabilityValue::Number((unsigned_value(data)? / 254.0 * 100.0).clamp(0.0, 100.0)),
            Some("%"),
            true,
        ),
        CapabilityKind::ColorTemperature => (
            CapabilityValue::Number(unsigned_value(data)?),
            Some("mired"),
            true,
        ),
        CapabilityKind::Occupancy | CapabilityKind::Contact => (
            CapabilityValue::Boolean(bitmap_value(data)? & 1 != 0),
            None,
            false,
        ),
        CapabilityKind::Energy => (
            CapabilityValue::Number(unsigned_value(data)?),
            Some("kWh"),
            false,
        ),
        CapabilityKind::Voltage => (
            CapabilityValue::Number(unsigned_value(data)? / 10.0),
            Some("V"),
            false,
        ),
        CapabilityKind::Current => (
            CapabilityValue::Number(unsigned_value(data)? / 1_000.0),
            Some("A"),
            false,
        ),
        CapabilityKind::Power => (
            CapabilityValue::Number(signed_value(data).or_else(|| unsigned_value(data))?),
            Some("W"),
            false,
        ),
        _ => return None,
    })
}

fn illuminance_lux(encoded: f64) -> f64 {
    if encoded <= 0.0 {
        0.0
    } else {
        10_f64.powf((encoded - 1.0) / 10_000.0)
    }
}

fn observation(
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    }
}

fn boolean_value(data: &Type) -> Option<bool> {
    match data {
        Type::Boolean(value) => bool::try_from(*value).ok(),
        _ => unsigned_value(data).map(|value| value != 0.0),
    }
}

fn bitmap_value(data: &Type) -> Option<u64> {
    match data {
        Type::Map8(value) => Some(u64::from(*value)),
        Type::Map16(value) => Some(u64::from(value.into_inner())),
        Type::Map32(value) => Some(u64::from(value.into_inner())),
        Type::Map64(value) => Some(*value),
        _ => unsigned_value(data).map(|value| value as u64),
    }
}

fn unsigned_value(data: &Type) -> Option<f64> {
    match data {
        Type::Uint8(value) => value.as_option().map(f64::from),
        Type::Uint16(value) => value.as_option().map(f64::from),
        Type::Uint24(value) => Option::<u32>::from(*value).map(f64::from),
        Type::Uint32(value) => value.as_option().map(f64::from),
        Type::Uint40(value) => Option::<u64>::from(*value).map(|value| value as f64),
        Type::Uint48(value) => Option::<u64>::from(*value).map(|value| value as f64),
        Type::Uint56(value) => Option::<u64>::from(*value).map(|value| value as f64),
        Type::Uint64(value) => value.as_option().map(|value| value as f64),
        _ => None,
    }
}

fn signed_value(data: &Type) -> Option<f64> {
    match data {
        Type::Int8(value) => value.as_option().map(f64::from),
        Type::Int16(value) => value.as_option().map(f64::from),
        Type::Int24(value) => Option::<i32>::from(*value).map(f64::from),
        Type::Int32(value) => value.as_option().map(f64::from),
        Type::Int40(value) => Option::<i64>::from(*value).map(|value| value as f64),
        Type::Int48(value) => Option::<i64>::from(*value).map(|value| value as f64),
        Type::Int56(value) => Option::<i64>::from(*value).map(|value| value as f64),
        Type::Int64(value) => value.as_option().map(|value| value as f64),
        _ => None,
    }
}

pub(super) fn seed_capability(cluster: u16) -> Option<ObservedCapability> {
    let (attribute, value, unit, writable) = match cluster {
        0x0001 => (0x0021, CapabilityValue::Number(0.0), Some("%"), false),
        0x0006 => (0x0000, CapabilityValue::Boolean(false), None, true),
        0x0008 => (0x0000, CapabilityValue::Number(0.0), Some("%"), true),
        0x0300 => (0x0007, CapabilityValue::Number(250.0), Some("mired"), true),
        0x0400 => (0x0000, CapabilityValue::Number(0.0), Some("lx"), false),
        0x0402 => (0x0000, CapabilityValue::Number(0.0), Some("°C"), false),
        0x0403 => (0x0000, CapabilityValue::Number(0.0), Some("hPa"), false),
        0x0405 => (0x0000, CapabilityValue::Number(0.0), Some("%"), false),
        0x0406 => (0x0000, CapabilityValue::Boolean(false), None, false),
        0x0500 => (0x0002, CapabilityValue::Boolean(false), None, false),
        0x0702 => (0x0000, CapabilityValue::Number(0.0), Some("kWh"), false),
        0x0B04 => (0x050B, CapabilityValue::Number(0.0), Some("W"), false),
        _ => return None,
    };
    let kind = crate::integrations::zigbee_cluster_capability(cluster, attribute)?;
    Some(observation(kind, value, unit, writable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_joined_clusters_to_typed_capabilities() {
        assert_eq!(
            seed_capability(0x0402).map(|value| value.kind),
            Some(CapabilityKind::Temperature)
        );
        assert_eq!(
            seed_capability(0x0006).map(|value| value.kind),
            Some(CapabilityKind::Switch)
        );
        assert_eq!(
            seed_capability(0x0300).map(|value| value.kind),
            Some(CapabilityKind::ColorTemperature)
        );
        assert!(seed_capability(0xFFFF).is_none());
    }

    #[test]
    fn decodes_standard_zcl_reports_into_platform_values() {
        let temperature = decode(
            0x0402,
            0x0000,
            &Type::Int16(apis_saltans_hw::core::types::Int16::new(2_210)),
        )
        .expect("temperature report");
        assert_eq!(temperature.value, CapabilityValue::Number(22.1));

        let humidity = decode(
            0x0405,
            0x0000,
            &Type::Uint16(apis_saltans_hw::core::types::Uint16::new(6_725)),
        )
        .expect("humidity report");
        assert_eq!(humidity.value, CapabilityValue::Number(67.25));

        let battery = decode(
            0x0001,
            0x0021,
            &Type::Uint8(apis_saltans_hw::core::types::Uint8::new(171)),
        )
        .expect("battery report");
        assert_eq!(battery.value, CapabilityValue::Number(85.5));

        let color_temperature = decode(
            0x0300,
            0x0007,
            &Type::Uint16(apis_saltans_hw::core::types::Uint16::new(370)),
        )
        .expect("color temperature report");
        assert_eq!(color_temperature.value, CapabilityValue::Number(370.0));
        assert_eq!(color_temperature.unit.as_deref(), Some("mired"));
        assert!(color_temperature.writable);
    }

    #[test]
    fn normalises_aqara_battery_voltage_to_percentage() {
        let data = Type::Uint8(apis_saltans_hw::core::types::Uint8::new(29));
        let battery = decode_with_quirk(0x0001, 0x0020, &data, Some(ZigbeeQuirk::Aqara))
            .expect("Aqara battery voltage");
        assert_eq!(battery.kind, CapabilityKind::Battery);
        assert_eq!(battery.value, CapabilityValue::Number(67.0));
        assert!(decode_with_quirk(0x0001, 0x0020, &data, None).is_none());
    }
}

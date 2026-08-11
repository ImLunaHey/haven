use super::{ComponentBatch, number, observation, slug};
use crate::domain::{CapabilityKind, CapabilityValue};
use serde_json::Value;

pub(super) fn map(configured_id: &str, device_name: &str, status: &Value) -> Vec<ComponentBatch> {
    let Some(objects) = status.as_object() else {
        return Vec::new();
    };
    let mut batches = Vec::new();
    for (name, value) in objects {
        if name == "Time" {
            continue;
        }
        let observations = if name == "ENERGY" {
            energy(value)
        } else {
            sensor(value)
        };
        if observations.is_empty() {
            continue;
        }
        let component = if name == "ENERGY" {
            "meter:0".into()
        } else {
            format!("sensor:{}", slug(name))
        };
        batches.push(ComponentBatch {
            address: super::super::address(configured_id, &component),
            name: format!("{device_name} · {name}"),
            observations,
        });
    }
    batches
}

fn energy(value: &Value) -> Vec<crate::integrations::ObservedCapability> {
    let mut values = Vec::new();
    for (field, name, kind, unit) in [
        ("Total", "Total energy", CapabilityKind::Energy, "kWh"),
        ("Power", "Power", CapabilityKind::Power, "W"),
        (
            "ApparentPower",
            "Apparent power",
            CapabilityKind::ApparentPower,
            "VA",
        ),
        (
            "ReactivePower",
            "Reactive power",
            CapabilityKind::ReactivePower,
            "var",
        ),
        ("Factor", "Power factor", CapabilityKind::PowerFactor, ""),
        ("Voltage", "Voltage", CapabilityKind::Voltage, "V"),
        ("Current", "Current", CapabilityKind::Current, "A"),
        ("Frequency", "Frequency", CapabilityKind::Frequency, "Hz"),
    ] {
        if let Some(item) = number(value, field, name, kind, (!unit.is_empty()).then_some(unit)) {
            values.push(item);
        }
    }
    values
}

fn sensor(value: &Value) -> Vec<crate::integrations::ObservedCapability> {
    let mut values = Vec::new();
    for (field, name, kind, unit) in [
        (
            "Temperature",
            "Temperature",
            CapabilityKind::Temperature,
            "°C",
        ),
        ("Humidity", "Humidity", CapabilityKind::Humidity, "%"),
        ("DewPoint", "Dew point", CapabilityKind::DewPoint, "°C"),
        (
            "Pressure",
            "Pressure",
            CapabilityKind::AtmosphericPressure,
            "hPa",
        ),
        (
            "Illuminance",
            "Illuminance",
            CapabilityKind::Illuminance,
            "lx",
        ),
        (
            "CO2",
            "Carbon dioxide",
            CapabilityKind::CarbonDioxide,
            "ppm",
        ),
        (
            "eCO2",
            "Equivalent CO₂",
            CapabilityKind::CarbonDioxide,
            "ppm",
        ),
        (
            "TVOC",
            "Volatile organic compounds",
            CapabilityKind::VolatileOrganicCompoundsParts,
            "ppb",
        ),
        ("PM1", "PM1", CapabilityKind::Pm1, "µg/m³"),
        ("PM2.5", "PM2.5", CapabilityKind::Pm25, "µg/m³"),
        ("PM10", "PM10", CapabilityKind::Pm10, "µg/m³"),
        ("Distance", "Distance", CapabilityKind::Distance, "cm"),
        ("Moisture", "Moisture", CapabilityKind::Moisture, "%"),
        ("Weight", "Weight", CapabilityKind::Weight, "g"),
    ] {
        if let Some(item) = number(value, field, name, kind, Some(unit)) {
            values.push(item);
        }
    }
    for (field, name) in [("Switch", "Switch"), ("Contact", "Contact")] {
        if let Some(raw) = value.get(field).and_then(Value::as_str) {
            values.push(observation(
                name,
                CapabilityKind::Contact,
                CapabilityValue::Boolean(matches!(
                    raw.to_ascii_uppercase().as_str(),
                    "ON" | "OPEN" | "1"
                )),
                None,
                false,
            ));
        }
    }
    values
}

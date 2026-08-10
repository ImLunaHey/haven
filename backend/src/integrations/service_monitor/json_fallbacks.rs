use serde_json::Value;

use crate::{domain::CapabilityKind, integrations::ObservedCapability};

use super::capabilities::{json_number, number, text};

pub(super) fn parse_weather_values(
    output: &mut Vec<ObservedCapability>,
    value: &Value,
    fields: &[(&str, CapabilityKind, Option<&str>)],
) {
    for (pointer, kind, unit) in fields {
        if let Some(value) = value.pointer(pointer).and_then(json_number) {
            output.push(number(kind.clone(), value, *unit));
        }
    }
}

pub(super) fn parse_environment_values(output: &mut Vec<ObservedCapability>, value: &Value) {
    for (keys, kind, unit) in [
        (
            &["temperature", "temp", "tempf", "tempc"][..],
            CapabilityKind::Temperature,
            Some("°C"),
        ),
        (
            &["humidity", "hum"][..],
            CapabilityKind::Humidity,
            Some("%"),
        ),
        (
            &["co2", "carbon_dioxide"][..],
            CapabilityKind::CarbonDioxide,
            Some("ppm"),
        ),
        (
            &["pm25", "pm2_5", "pm2.5"][..],
            CapabilityKind::Pm25,
            Some("µg/m³"),
        ),
        (&["pm10"][..], CapabilityKind::Pm10, Some("µg/m³")),
        (
            &["voc", "tvoc"][..],
            CapabilityKind::VolatileOrganicCompounds,
            Some("µg/m³"),
        ),
        (
            &["pressure", "baromrelin", "baromabsin"][..],
            CapabilityKind::AtmosphericPressure,
            Some("hPa"),
        ),
        (&["radon"][..], CapabilityKind::Radon, Some("Bq/m³")),
        (&["aqi", "air_quality_index"][..], CapabilityKind::Aqi, None),
        (
            &["power", "active_power_w"][..],
            CapabilityKind::Power,
            Some("W"),
        ),
        (
            &["energy", "total_power_import_kwh"][..],
            CapabilityKind::Energy,
            Some("kWh"),
        ),
        (
            &["flow", "flow_rate"][..],
            CapabilityKind::VolumeFlowRate,
            Some("L/min"),
        ),
        (&["water", "usage"][..], CapabilityKind::Water, Some("L")),
        (&["total", "price"][..], CapabilityKind::Monetary, None),
    ] {
        if let Some(value) = find_numeric_key(value, keys, 0) {
            output.push(number(kind, value, unit));
        }
    }
}

pub(super) fn parse_personal_values(output: &mut Vec<ObservedCapability>, value: &Value) {
    if let Some(name) = find_text_key(value, &["name", "display_name", "email", "domain"], 0) {
        output.push(text(CapabilityKind::Text, name));
    }
    for (keys, kind, unit) in [
        (
            &["quota", "used", "storage_used", "size"][..],
            CapabilityKind::DataSize,
            Some("B"),
        ),
        (
            &["count", "total", "result_size_estimate"][..],
            CapabilityKind::Count,
            None,
        ),
        (
            &["battery", "battery_level"][..],
            CapabilityKind::Battery,
            Some("%"),
        ),
        (
            &["distance", "distance_m"][..],
            CapabilityKind::Distance,
            Some("m"),
        ),
        (
            &["glucose", "glucose_value"][..],
            CapabilityKind::BloodGlucoseConcentration,
            Some("mg/dL"),
        ),
        (
            &["weight", "weight_kg"][..],
            CapabilityKind::Weight,
            Some("kg"),
        ),
        (&["balance", "amount"][..], CapabilityKind::Monetary, None),
    ] {
        if let Some(value) = find_numeric_key(value, keys, 0) {
            output.push(number(kind, value, unit));
        }
    }
    if output.len() == 1
        && let Some(array) = value.as_array()
    {
        output.push(number(CapabilityKind::Count, array.len() as f64, None));
    }
}

pub(super) fn parse_travel_values(output: &mut Vec<ObservedCapability>, value: &Value) {
    for (keys, kind, unit) in [
        (
            &["duration", "travel_time", "duration_in_traffic", "time"][..],
            CapabilityKind::Duration,
            Some("s"),
        ),
        (
            &["distance", "distance_meters", "length"][..],
            CapabilityKind::Distance,
            Some("m"),
        ),
        (
            &["delay", "delay_seconds"][..],
            CapabilityKind::Duration,
            Some("s"),
        ),
        (
            &["available_bikes", "bikes", "departures", "count"][..],
            CapabilityKind::Count,
            None,
        ),
    ] {
        if let Some(value) = find_numeric_key(value, keys, 0) {
            output.push(number(kind, value, unit));
        }
    }
    if output.len() == 1 {
        let count = value
            .as_array()
            .map(Vec::len)
            .or_else(|| value.as_object().map(serde_json::Map::len));
        if let Some(count) = count {
            output.push(number(CapabilityKind::Count, count as f64, None));
        }
    }
}

fn find_numeric_key(value: &Value, keys: &[&str], depth: usize) -> Option<f64> {
    if depth > 12 {
        return None;
    }
    match value {
        Value::Object(object) => {
            for (key, candidate) in object {
                let normalized = key.to_ascii_lowercase().replace(['-', ' '], "_");
                if keys.iter().any(|expected| normalized == *expected)
                    && let Some(value) = json_number(candidate)
                {
                    return Some(value);
                }
            }
            object
                .values()
                .find_map(|candidate| find_numeric_key(candidate, keys, depth + 1))
        }
        Value::Array(array) => array
            .iter()
            .find_map(|candidate| find_numeric_key(candidate, keys, depth + 1)),
        _ => None,
    }
}

fn find_text_key(value: &Value, keys: &[&str], depth: usize) -> Option<String> {
    if depth > 12 {
        return None;
    }
    match value {
        Value::Object(object) => {
            for (key, candidate) in object {
                let normalized = key.to_ascii_lowercase().replace(['-', ' '], "_");
                if keys.iter().any(|expected| normalized == *expected)
                    && let Some(value) = candidate.as_str()
                {
                    return Some(value.to_owned());
                }
            }
            object
                .values()
                .find_map(|candidate| find_text_key(candidate, keys, depth + 1))
        }
        Value::Array(array) => array
            .iter()
            .find_map(|candidate| find_text_key(candidate, keys, depth + 1)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nested_environment_values() {
        let mut output = Vec::new();
        parse_environment_values(
            &mut output,
            &serde_json::json!({"data":{"temperature":21.4,"humidity":48,"co2":612}}),
        );
        assert_eq!(output.len(), 3);
    }

    #[test]
    fn recursive_search_is_depth_bounded() {
        let mut value = serde_json::json!({"temperature": 21});
        for _ in 0..14 {
            value = serde_json::json!({"nested": value});
        }
        let mut output = Vec::new();
        parse_environment_values(&mut output, &value);
        assert!(output.is_empty());
    }
}

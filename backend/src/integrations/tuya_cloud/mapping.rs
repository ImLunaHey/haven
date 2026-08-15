use serde_json::{Value, json};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::client::{DeviceSnapshot, Specification, SpecificationItem};

pub fn device_address(protocol: &str, device_id: &str) -> String {
    format!("{protocol}:{device_id}")
}

pub fn observations(snapshot: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let mut output = vec![boolean(
        "Cloud connectivity",
        CapabilityKind::Connectivity,
        snapshot.device.online,
        false,
    )];
    for status in &snapshot.device.status {
        let code = status.code.as_str();
        let spec = specification(&snapshot.specification.status, code);
        let writable = specification(&snapshot.specification.functions, code).is_some();
        let Some((kind, value, unit)) = map_value(code, &status.value, spec) else {
            continue;
        };
        output.push(ObservedCapability {
            name: Some(display_name(code)),
            kind,
            value,
            unit,
            writable: writable && writable_kind(code),
            options: options(spec),
        });
    }
    output
}

pub fn command(
    specification: &Specification,
    kind: &CapabilityKind,
    capability_name: &str,
    value: &CapabilityValue,
) -> Option<(String, Value)> {
    let candidates = codes_for_kind(kind);
    let item = specification
        .functions
        .iter()
        .find(|item| {
            candidates.contains(&item.code.as_str())
                && display_name(&item.code).eq_ignore_ascii_case(capability_name)
        })
        .or_else(|| {
            specification
                .functions
                .iter()
                .find(|item| candidates.contains(&item.code.as_str()))
        })?;
    let raw = match value {
        CapabilityValue::Boolean(value) => json!(value),
        CapabilityValue::Number(value) => json!(denormalise(*value, item)),
        CapabilityValue::Text(value) => {
            let value = match (kind, value.as_str()) {
                (CapabilityKind::CoverState, "open" | "opening") => "open",
                (CapabilityKind::CoverState, "closed" | "closing") => "close",
                (CapabilityKind::CoverState, "paused") => "stop",
                (CapabilityKind::Lock, "locked" | "lock") => "lock",
                (CapabilityKind::Lock, "unlocked" | "unlock") => "unlock",
                _ => value,
            };
            json!(value)
        }
        _ => return None,
    };
    Some((item.code.clone(), raw))
}

fn map_value(
    code: &str,
    value: &Value,
    spec: Option<&SpecificationItem>,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    if switch_code(code) {
        return Some((
            CapabilityKind::Switch,
            CapabilityValue::Boolean(value.as_bool()?),
            None,
        ));
    }
    let mapped = match code {
        "bright_value" | "bright_value_v2" | "brightness" => {
            number(CapabilityKind::Brightness, value, spec, Some("%"))
        }
        "temp_value" | "temp_value_v2" | "colour_temperature" => {
            number(CapabilityKind::ColorTemperature, value, spec, Some("K"))
        }
        "temp_current"
        | "temp_current_2"
        | "temp_current_external"
        | "temp_indoor"
        | "va_temperature"
        | "sensor_temperature" => number(CapabilityKind::Temperature, value, spec, Some("°C")),
        "temp_current_f" | "temp_current_external_f" => {
            number(CapabilityKind::Temperature, value, spec, Some("°F"))
        }
        "temp_set" | "temp" => number(CapabilityKind::TargetTemperature, value, spec, Some("°C")),
        "temp_set_f" => number(CapabilityKind::TargetTemperature, value, spec, Some("°F")),
        "humidity" | "humidity_current" | "humidity_value" | "va_humidity" | "sensor_humidity" => {
            number(CapabilityKind::Humidity, value, spec, Some("%"))
        }
        "humidity_set" => number(CapabilityKind::TargetHumidity, value, spec, Some("%")),
        "battery_percentage" | "battery_value" | "va_battery" => {
            number(CapabilityKind::Battery, value, spec, Some("%"))
        }
        "cur_power" | "power" | "work_power" => {
            number(CapabilityKind::Power, value, spec, Some("W"))
        }
        "add_ele" | "forward_energy_total" | "total_forward_energy" | "power_total" => {
            number(CapabilityKind::Energy, value, spec, Some("kWh"))
        }
        "cur_current" => number(CapabilityKind::Current, value, spec, Some("mA")),
        "cur_voltage" => number(CapabilityKind::Voltage, value, spec, Some("V")),
        "pir" | "motion_state" | "presence_state" => boolean_value(CapabilityKind::Motion, value),
        "doorcontact_state" | "doorcontact_state_2" | "doorcontact_state_3" => {
            boolean_value(CapabilityKind::Contact, value)
        }
        "watersensor_state" | "water_sensor_state" => boolean_value(CapabilityKind::Water, value),
        "smoke_sensor_state" | "smoke_sensor_status" => {
            detected_value(CapabilityKind::Smoke, value)
        }
        "gas_sensor_state" | "gas_sensor_status" => {
            detected_value(CapabilityKind::GasDetected, value)
        }
        "co_status" | "co_state" => detected_value(CapabilityKind::CarbonMonoxide, value),
        "pm25" | "pm25_value" => number(CapabilityKind::Pm25, value, spec, Some("µg/m³")),
        "pm10" => number(CapabilityKind::Pm10, value, spec, Some("µg/m³")),
        "co2_value" | "eco2" => number(CapabilityKind::CarbonDioxide, value, spec, Some("ppm")),
        "voc_value" | "tvoc" => number(CapabilityKind::VolatileOrganicCompounds, value, spec, None),
        "illuminance_value" | "bright_value_1" => {
            number(CapabilityKind::Illuminance, value, spec, Some("lx"))
        }
        "percent_state" | "position" => {
            number(CapabilityKind::CoverPosition, value, spec, Some("%"))
        }
        "control" | "control_2" | "work_state" if value.is_string() => {
            text(CapabilityKind::CoverState, value)
        }
        "mode" | "work_mode" if value.is_string() => text(CapabilityKind::HvacMode, value),
        "fan_speed_percent" => number(CapabilityKind::FanPercentage, value, spec, Some("%")),
        "fan_speed" | "fan_speed_enum" if value.is_string() => {
            text(CapabilityKind::FanPresetMode, value)
        }
        "lock" if value.is_string() => text(CapabilityKind::Lock, value),
        "siren_switch" => boolean_value(CapabilityKind::Siren, value),
        "fault" => Some((
            CapabilityKind::Problem,
            CapabilityValue::Boolean(!is_clear(value)),
            None,
        )),
        _ => colour_value(code, value),
    };
    mapped
}

fn colour_value(
    code: &str,
    value: &Value,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    if !matches!(code, "colour_data" | "colour_data_v2") {
        return None;
    }
    let object = value.as_object().cloned().or_else(|| {
        serde_json::from_str::<Value>(value.as_str()?)
            .ok()?
            .as_object()
            .cloned()
    })?;
    let hue = object.get("h")?.as_f64()?;
    let saturation = object.get("s")?.as_f64()?;
    Some((
        CapabilityKind::Text,
        CapabilityValue::Text(format!("hue {hue:.0}°, saturation {saturation:.0}%")),
        None,
    ))
}

fn number(
    kind: CapabilityKind,
    value: &Value,
    spec: Option<&SpecificationItem>,
    fallback_unit: Option<&str>,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    let raw = value.as_f64()?;
    let scale = spec
        .and_then(specification_values)
        .and_then(|value| value.get("scale")?.as_i64())
        .unwrap_or(0);
    let value = raw / 10_f64.powi(i32::try_from(scale).ok()?);
    let unit = spec
        .and_then(specification_values)
        .and_then(|value| value.get("unit")?.as_str().map(str::to_owned))
        .filter(|unit| !unit.is_empty())
        .or_else(|| fallback_unit.map(str::to_owned));
    Some((kind, CapabilityValue::Number(value), unit))
}

fn boolean_value(
    kind: CapabilityKind,
    value: &Value,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    let value = value.as_bool().or_else(|| {
        value.as_str().map(|value| {
            matches!(
                value,
                "true" | "active" | "pir" | "present" | "wet" | "open"
            )
        })
    })?;
    Some((kind, CapabilityValue::Boolean(value), None))
}

fn detected_value(
    kind: CapabilityKind,
    value: &Value,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    let detected = value.as_bool().unwrap_or_else(|| {
        value
            .as_str()
            .is_some_and(|value| !matches!(value, "normal" | "clear" | "none" | "false"))
    });
    Some((kind, CapabilityValue::Boolean(detected), None))
}

fn text(
    kind: CapabilityKind,
    value: &Value,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    Some((kind, CapabilityValue::Text(value.as_str()?.into()), None))
}

fn is_clear(value: &Value) -> bool {
    value.as_i64() == Some(0)
        || value
            .as_str()
            .is_some_and(|value| matches!(value, "0" | "normal" | "clear" | "none"))
}

fn specification<'a>(items: &'a [SpecificationItem], code: &str) -> Option<&'a SpecificationItem> {
    items.iter().find(|item| item.code == code)
}

fn specification_values(item: &SpecificationItem) -> Option<Value> {
    serde_json::from_str(&item.values).ok()
}

fn options(item: Option<&SpecificationItem>) -> Vec<String> {
    item.and_then(specification_values)
        .and_then(|value| value.get("range")?.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect()
}

fn denormalise(value: f64, item: &SpecificationItem) -> i64 {
    let scale = specification_values(item)
        .and_then(|value| value.get("scale")?.as_i64())
        .unwrap_or(0);
    (value * 10_f64.powi(i32::try_from(scale).unwrap_or_default())).round() as i64
}

fn writable_kind(code: &str) -> bool {
    switch_code(code)
        || matches!(
            code,
            "bright_value"
                | "bright_value_v2"
                | "brightness"
                | "temp_value"
                | "temp_value_v2"
                | "colour_temperature"
                | "temp_set"
                | "temp_set_f"
                | "humidity_set"
                | "percent_control"
                | "position"
                | "control"
                | "mode"
                | "work_mode"
                | "fan_speed_percent"
                | "fan_speed"
                | "fan_speed_enum"
                | "lock"
                | "siren_switch"
        )
}

fn switch_code(code: &str) -> bool {
    code == "switch"
        || code == "switch_led"
        || code == "switch_fan"
        || code.strip_prefix("switch_").is_some_and(|suffix| {
            suffix.parse::<u8>().is_ok()
                || suffix
                    .strip_prefix("usb")
                    .is_some_and(|value| value.parse::<u8>().is_ok())
        })
}

fn codes_for_kind(kind: &CapabilityKind) -> &'static [&'static str] {
    match kind {
        CapabilityKind::Switch => &[
            "switch",
            "switch_led",
            "switch_fan",
            "switch_1",
            "switch_2",
            "switch_3",
            "switch_4",
            "switch_5",
            "switch_6",
            "switch_7",
            "switch_8",
            "switch_usb1",
            "switch_usb2",
            "switch_usb3",
            "switch_usb4",
        ],
        CapabilityKind::Brightness => &["bright_value_v2", "bright_value", "brightness"],
        CapabilityKind::ColorTemperature => &["temp_value_v2", "temp_value", "colour_temperature"],
        CapabilityKind::TargetTemperature => &["temp_set", "temp_set_f", "temp"],
        CapabilityKind::TargetHumidity => &["humidity_set"],
        CapabilityKind::CoverPosition => &["percent_control", "position"],
        CapabilityKind::CoverState => &["control", "control_2"],
        CapabilityKind::HvacMode => &["mode", "work_mode"],
        CapabilityKind::FanPercentage => &["fan_speed_percent"],
        CapabilityKind::FanPresetMode => &["fan_speed", "fan_speed_enum"],
        CapabilityKind::Lock => &["lock"],
        CapabilityKind::Siren => &["siren_switch"],
        _ => &[],
    }
}

fn display_name(code: &str) -> String {
    code.split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn boolean(name: &str, kind: CapabilityKind, value: bool, writable: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::tuya_cloud::client::{
        Device, DeviceSnapshot, Specification, SpecificationItem, Status,
    };

    fn snapshot() -> DeviceSnapshot {
        DeviceSnapshot {
            device: Device {
                id: "device".into(),
                name: "Desk plug".into(),
                category: "cz".into(),
                product_id: Some("product".into()),
                product_name: Some("Plug".into()),
                online: true,
                status: vec![
                    Status {
                        code: "switch_1".into(),
                        value: json!(true),
                    },
                    Status {
                        code: "cur_power".into(),
                        value: json!(425),
                    },
                ],
            },
            specification: Specification {
                functions: vec![SpecificationItem {
                    code: "switch_1".into(),
                    value_type: "Boolean".into(),
                    values: "{}".into(),
                }],
                status: vec![SpecificationItem {
                    code: "cur_power".into(),
                    value_type: "Integer".into(),
                    values: r#"{"scale":1,"unit":"W"}"#.into(),
                }],
            },
        }
    }

    #[test]
    fn maps_scaled_status_and_only_advertised_controls() {
        let observations = observations(&snapshot());
        assert!(
            observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Switch && item.writable)
        );
        assert!(
            observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Power
                    && item.value == CapabilityValue::Number(42.5)
                    && !item.writable)
        );
    }

    #[test]
    fn commands_restore_provider_scale() {
        let specification = Specification {
            functions: vec![SpecificationItem {
                code: "bright_value_v2".into(),
                value_type: "Integer".into(),
                values: r#"{"scale":1}"#.into(),
            }],
            status: vec![],
        };
        let command = command(
            &specification,
            &CapabilityKind::Brightness,
            "Bright Value V2",
            &CapabilityValue::Number(75.0),
        )
        .unwrap();
        assert_eq!(command, ("bright_value_v2".into(), json!(750)));
    }
}

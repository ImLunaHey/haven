use serde_json::{Map, Value, json};

use crate::domain::{CapabilityKind, CapabilityValue};

use super::DeviceSnapshot;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    ServiceState {
        device_id: String,
        service_id: String,
        state: Value,
    },
    IntrusionAction(&'static str, Option<Value>),
    WaterAlarmMute,
}

pub fn command(
    device: &DeviceSnapshot,
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Command> {
    if let Some(command) = intrusion_command(device, kind, value) {
        return Some(command);
    }
    if device.id == "water-alarm-system"
        && name == "Mute water alarm"
        && *kind == CapabilityKind::ButtonEvent
        && matches!(value, CapabilityValue::Text(action) if action == "press")
    {
        return Some(Command::WaterAlarmMute);
    }
    device.services.values().find_map(|service| {
        let id = service.id.to_ascii_lowercase();
        let mut patch = service_patch(&id, name, kind, value)?;
        if let Some(state_type) = service.state.get("@type") {
            patch.insert("@type".into(), state_type.clone());
        }
        Some(Command::ServiceState {
            device_id: device.id.clone(),
            service_id: service.id.clone(),
            state: Value::Object(patch),
        })
    })
}

fn intrusion_command(
    device: &DeviceSnapshot,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Command> {
    if device.id != "intrusion-system" || *kind != CapabilityKind::AlarmState {
        return None;
    }
    let CapabilityValue::Text(mode) = value else {
        return None;
    };
    match mode.as_str() {
        "disarmed" => Some(Command::IntrusionAction("disarm", None)),
        "armed_home" => Some(arm("1")),
        "armed_away" => Some(arm("0")),
        _ => None,
    }
}

fn arm(profile_id: &str) -> Command {
    Command::IntrusionAction(
        "arm",
        Some(json!({"@type":"armRequest","profileId":profile_id})),
    )
}

fn service_patch(
    id: &str,
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Map<String, Value>> {
    match id {
        "powerswitch" | "binaryswitch" => switch_patch(id, kind, value),
        "roomclimatecontrol" | "heatingcircuit" => climate_patch(name, kind, value),
        "shuttercontrol" | "blindscontrol" => cover_patch(name, kind, value),
        "watervalve" | "watersystem" => water_patch(name, kind, value),
        _ => None,
    }
}

fn switch_patch(
    id: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Map<String, Value>> {
    let (CapabilityKind::Switch, CapabilityValue::Boolean(on)) = (kind, value) else {
        return None;
    };
    let mut patch = Map::new();
    if id == "powerswitch" {
        patch.insert("switchState".into(), json!(if *on { "ON" } else { "OFF" }));
    } else {
        patch.insert("on".into(), json!(on));
    }
    Some(patch)
}

fn climate_patch(
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Map<String, Value>> {
    let (key, value) = match (name, kind, value) {
        (
            "Target temperature",
            CapabilityKind::TargetTemperature,
            CapabilityValue::Number(value),
        ) if (5.0..=35.0).contains(value) => ("setpointTemperature", json!(value)),
        ("HVAC mode", CapabilityKind::HvacMode, CapabilityValue::Text(mode))
            if matches!(mode.as_str(), "automatic" | "manual") =>
        {
            ("operationMode", json!(mode.to_ascii_uppercase()))
        }
        (
            name @ ("Boost" | "Summer mode" | "Low mode"),
            CapabilityKind::Switch,
            CapabilityValue::Boolean(on),
        ) => (
            match name {
                "Boost" => "boostMode",
                "Summer mode" => "summerMode",
                _ => "low",
            },
            json!(on),
        ),
        _ => return None,
    };
    Some([(key.into(), value)].into_iter().collect())
}

fn cover_patch(
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Map<String, Value>> {
    let (key, value) = match (name, kind, value) {
        ("Position", CapabilityKind::CoverPosition, CapabilityValue::Number(value))
            if (0.0..=100.0).contains(value) =>
        {
            ("level", value / 100.0)
        }
        ("Tilt", CapabilityKind::CoverTilt, CapabilityValue::Number(value))
            if (0.0..=100.0).contains(value) =>
        {
            ("tilt", value / 100.0)
        }
        ("Cover state", CapabilityKind::CoverState, CapabilityValue::Text(action))
            if action == "open" =>
        {
            ("level", 1.0)
        }
        ("Cover state", CapabilityKind::CoverState, CapabilityValue::Text(action))
            if action == "close" =>
        {
            ("level", 0.0)
        }
        _ => return None,
    };
    Some([(key.into(), json!(value))].into_iter().collect())
}

fn water_patch(
    name: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<Map<String, Value>> {
    let (key, value) = match (name, kind, value) {
        ("Water valve", CapabilityKind::Water, CapabilityValue::Boolean(open)) => {
            ("open", json!(open))
        }
        ("Valve position", CapabilityKind::ValvePosition, CapabilityValue::Number(value))
            if (0.0..=100.0).contains(value) =>
        {
            ("position", json!(value / 100.0))
        }
        _ => return None,
    };
    Some([(key.into(), value)].into_iter().collect())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use serde_json::json;

    use super::*;
    use crate::integrations::bosch_shc::ServiceSnapshot;

    fn device(service: &str, state: Value) -> DeviceSnapshot {
        DeviceSnapshot {
            controller_config_id: "home".into(),
            controller_identity: "shc".into(),
            id: "one".into(),
            name: "Office".into(),
            model: None,
            serial: None,
            available: true,
            services: [(
                service.into(),
                ServiceSnapshot {
                    id: service.into(),
                    state,
                },
            )]
            .into_iter()
            .collect::<HashMap<_, _>>(),
        }
    }

    #[test]
    fn builds_bounded_climate_and_cover_writes() {
        let thermostat = device(
            "RoomClimateControl",
            json!({"@type":"roomClimateControlState"}),
        );
        assert!(matches!(
            command(
                &thermostat,
                "Target temperature",
                &CapabilityKind::TargetTemperature,
                &CapabilityValue::Number(21.0)
            ),
            Some(Command::ServiceState { .. })
        ));
        assert!(
            command(
                &thermostat,
                "Target temperature",
                &CapabilityKind::TargetTemperature,
                &CapabilityValue::Number(99.0)
            )
            .is_none()
        );
        let blind = device("ShutterControl", json!({"@type":"shutterControlState"}));
        assert!(matches!(
            command(
                &blind,
                "Position",
                &CapabilityKind::CoverPosition,
                &CapabilityValue::Number(25.0)
            ),
            Some(Command::ServiceState { .. })
        ));
    }

    #[test]
    fn outdoor_siren_has_no_direct_write_mapping() {
        let siren = device("OutdoorSiren", json!({}));
        assert!(
            command(
                &siren,
                "Siren",
                &CapabilityKind::Siren,
                &CapabilityValue::Boolean(false)
            )
            .is_none()
        );
    }

    #[test]
    fn water_alarm_only_maps_the_explicit_mute_press() {
        let mut water_alarm = device("WaterAlarmSystem", json!({}));
        water_alarm.id = "water-alarm-system".into();
        assert_eq!(
            command(
                &water_alarm,
                "Mute water alarm",
                &CapabilityKind::ButtonEvent,
                &CapabilityValue::Text("press".into())
            ),
            Some(Command::WaterAlarmMute)
        );
        assert!(
            command(
                &water_alarm,
                "Mute water alarm",
                &CapabilityKind::ButtonEvent,
                &CapabilityValue::Text("idle".into())
            )
            .is_none()
        );
    }
}

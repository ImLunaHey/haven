use crate::{
    config::{DeviceEnergyEstimateConfig, EnergyConfig},
    domain::{Capability, CapabilityKind, CapabilityValue, Device},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct EstimatedLoad {
    pub(super) power_w: f64,
}

#[derive(Debug, Clone, Copy)]
struct PowerProfile {
    active_w: f64,
    standby_w: f64,
    always_on: bool,
}

pub(super) fn load(device: &Device, config: &EnergyConfig) -> Option<EstimatedLoad> {
    if !config.estimate_unmetered {
        return None;
    }

    let profile =
        configured_profile(device, config).or_else(|| inferred_profile(device, config))?;
    let activity = if profile.always_on {
        1.0
    } else {
        activity_factor(device)?
    };
    let power_w = if device.available {
        profile.standby_w + (profile.active_w - profile.standby_w) * activity
    } else {
        0.0
    };
    Some(EstimatedLoad {
        power_w: power_w.max(0.0),
    })
}

fn configured_profile(device: &Device, config: &EnergyConfig) -> Option<PowerProfile> {
    config
        .device_estimates
        .iter()
        .find(|estimate| matches_device(device, estimate))
        .map(|estimate| PowerProfile {
            active_w: estimate.active_power_w,
            standby_w: estimate.standby_power_w,
            always_on: estimate.always_on,
        })
}

fn matches_device(device: &Device, estimate: &DeviceEnergyEstimateConfig) -> bool {
    let target = estimate.device.trim();
    device.id.to_string().eq_ignore_ascii_case(target)
        || device.name.eq_ignore_ascii_case(target)
        || device
            .metadata
            .address
            .as_deref()
            .is_some_and(|address| address.eq_ignore_ascii_case(target))
}

fn inferred_profile(device: &Device, config: &EnergyConfig) -> Option<PowerProfile> {
    let name = device.name.to_lowercase();
    let has = |kind| {
        device
            .capabilities
            .iter()
            .any(|capability| capability.kind == kind)
    };
    let has_switch = has(CapabilityKind::Switch) || has(CapabilityKind::Plug);
    let is_light = has(CapabilityKind::Brightness)
        || has(CapabilityKind::ColorTemperature)
        || has(CapabilityKind::ColorHue)
        || has(CapabilityKind::ColorX)
        || has(CapabilityKind::LightMatrix)
        || (has_switch && (name.contains("light") || name.contains("lamp")));
    if is_light {
        return Some(PowerProfile {
            active_w: config.light_active_w,
            standby_w: config.light_standby_w,
            always_on: false,
        });
    }

    if has(CapabilityKind::Fan) || (has_switch && name.contains("fan")) {
        return Some(PowerProfile {
            active_w: config.fan_active_w,
            standby_w: config.fan_standby_w,
            always_on: false,
        });
    }

    if has(CapabilityKind::Media) {
        return Some(PowerProfile {
            active_w: config.media_active_w,
            standby_w: config.media_standby_w,
            always_on: false,
        });
    }

    None
}

fn activity_factor(device: &Device) -> Option<f64> {
    let switch = capability(device, &[CapabilityKind::Switch, CapabilityKind::Plug]);
    if switch.and_then(boolean_state) == Some(false) {
        return Some(0.0);
    }

    if let Some(brightness) =
        capability(device, &[CapabilityKind::Brightness]).and_then(number_state)
    {
        return Some(normalized_level(brightness));
    }
    if let Some(fan) = capability(device, &[CapabilityKind::Fan]) {
        if let Some(value) = boolean_state(fan) {
            return Some(boolean_factor(value));
        }
        if let Some(value) = number_state(fan) {
            return Some(normalized_level(value));
        }
        if let Some(value) = text_state(fan) {
            return Some(boolean_factor(value));
        }
    }
    if let Some(media) = capability(device, &[CapabilityKind::Media]) {
        if let Some(value) = boolean_state(media) {
            return Some(boolean_factor(value));
        }
        if let Some(value) = text_state(media) {
            return Some(boolean_factor(value));
        }
    }
    switch.and_then(boolean_state).map(boolean_factor)
}

fn boolean_factor(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

fn capability<'a>(device: &'a Device, kinds: &[CapabilityKind]) -> Option<&'a Capability> {
    device
        .capabilities
        .iter()
        .find(|capability| kinds.contains(&capability.kind))
}

fn boolean_state(capability: &Capability) -> Option<bool> {
    match &capability.value {
        CapabilityValue::Boolean(value) => Some(*value),
        CapabilityValue::Number(value) => Some(*value > 0.0),
        CapabilityValue::Text(value) => text_boolean(value),
        _ => None,
    }
}

fn number_state(capability: &Capability) -> Option<f64> {
    capability.value.number()
}

fn text_state(capability: &Capability) -> Option<bool> {
    match &capability.value {
        CapabilityValue::Text(value) => text_boolean(value),
        _ => None,
    }
}

fn text_boolean(value: &str) -> Option<bool> {
    match value.trim().to_lowercase().as_str() {
        "on" | "active" | "playing" | "running" | "open" => Some(true),
        "off" | "inactive" | "paused" | "idle" | "standby" | "closed" => Some(false),
        _ => None,
    }
}

fn normalized_level(value: f64) -> f64 {
    if value > 1.0 {
        (value / 100.0).clamp(0.0, 1.0)
    } else {
        value.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CapabilityConstraints, DeviceMetadata};
    use uuid::Uuid;

    fn capability(kind: CapabilityKind, value: CapabilityValue) -> Capability {
        Capability {
            id: Uuid::new_v4(),
            kind,
            name: "State".into(),
            writable: true,
            unit: None,
            value,
            state_class: None,
            options: Vec::new(),
            constraints: Some(CapabilityConstraints::default()),
        }
    }

    fn device(name: &str, capabilities: Vec<Capability>) -> Device {
        Device {
            id: Uuid::new_v4(),
            room_id: Some(Uuid::new_v4()),
            name: name.into(),
            available: true,
            capabilities,
            metadata: DeviceMetadata::default(),
        }
    }

    #[test]
    fn estimates_a_dimmed_light_from_its_live_state() {
        let light = device(
            "Floor Lamp",
            vec![
                capability(CapabilityKind::Switch, CapabilityValue::Boolean(true)),
                capability(CapabilityKind::Brightness, CapabilityValue::Number(50.0)),
            ],
        );
        let estimate = load(&light, &EnergyConfig::default()).expect("light estimate");
        assert!((estimate.power_w - 4.7).abs() < 0.000_001);
    }

    #[test]
    fn estimates_standby_when_a_light_is_off() {
        let light = device(
            "Ceiling Light",
            vec![capability(
                CapabilityKind::Switch,
                CapabilityValue::Boolean(false),
            )],
        );
        assert_eq!(
            load(&light, &EnergyConfig::default()),
            Some(EstimatedLoad { power_w: 0.4 })
        );
    }

    #[test]
    fn does_not_treat_an_illuminance_sensor_as_a_light_load() {
        let sensor = device(
            "Light Sensor",
            vec![capability(
                CapabilityKind::Illuminance,
                CapabilityValue::Number(120.0),
            )],
        );
        assert_eq!(load(&sensor, &EnergyConfig::default()), None);
    }

    #[test]
    fn configured_always_on_load_matches_a_protocol_address() {
        let mut appliance = device("Storage server", Vec::new());
        appliance.metadata.address = Some("server:nova".into());
        let config = EnergyConfig {
            device_estimates: vec![DeviceEnergyEstimateConfig {
                device: "server:nova".into(),
                active_power_w: 48.0,
                standby_power_w: 4.0,
                always_on: true,
            }],
            ..EnergyConfig::default()
        };
        assert_eq!(
            load(&appliance, &config),
            Some(EstimatedLoad { power_w: 48.0 })
        );
    }

    #[test]
    fn estimates_can_be_disabled_without_changing_device_state() {
        let light = device(
            "Desk Light",
            vec![capability(
                CapabilityKind::Switch,
                CapabilityValue::Boolean(true),
            )],
        );
        let config = EnergyConfig {
            estimate_unmetered: false,
            ..EnergyConfig::default()
        };
        assert_eq!(load(&light, &config), None);
    }
}

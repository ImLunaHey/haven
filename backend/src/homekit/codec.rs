use hap_controller::{Accessory, CharValue, CharacteristicType, Discovered};

use crate::domain::{CapabilityKind, CapabilityValue, HomeKitAccessorySummary};

pub(super) fn accessory_summary(accessory: &Discovered) -> HomeKitAccessorySummary {
    HomeKitAccessorySummary {
        id: accessory.id().to_owned(),
        name: accessory.name().to_owned(),
        paired: accessory.paired(),
        category: accessory.category(),
        transport: match accessory {
            Discovered::Ip(_) => "ip",
            Discovered::Ble(_) => "bluetooth",
        }
        .into(),
    }
}

pub(super) fn characteristic_text(
    accessory: &Accessory,
    kind: CharacteristicType,
) -> Option<String> {
    accessory
        .services
        .iter()
        .flat_map(|service| &service.characteristics)
        .find(|characteristic| characteristic.char_type == kind)
        .and_then(|characteristic| match characteristic.value.as_ref() {
            Some(CharValue::Str(value)) if !value.trim().is_empty() => Some(value.clone()),
            _ => None,
        })
}

pub(super) fn observation(
    characteristic: &CharacteristicType,
    value: Option<&CharValue>,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    let (kind, unit) = observation_kind(characteristic)?;
    let (_, value, _) = observation_from_value(&kind, value?)?;
    Some((kind, value, unit.map(str::to_owned)))
}

fn observation_kind(
    characteristic: &CharacteristicType,
) -> Option<(CapabilityKind, Option<&'static str>)> {
    Some(match characteristic {
        CharacteristicType::CurrentTemperature => (CapabilityKind::Temperature, Some("°C")),
        CharacteristicType::CurrentRelativeHumidity => (CapabilityKind::Humidity, Some("%")),
        CharacteristicType::On => (CapabilityKind::Switch, None),
        CharacteristicType::Brightness => (CapabilityKind::Brightness, Some("%")),
        CharacteristicType::MotionDetected => (CapabilityKind::Motion, None),
        CharacteristicType::OccupancyDetected => (CapabilityKind::Occupancy, None),
        CharacteristicType::CurrentAmbientLightLevel => (CapabilityKind::Illuminance, Some("lx")),
        CharacteristicType::BatteryLevel => (CapabilityKind::Battery, Some("%")),
        CharacteristicType::StatusLowBattery => (CapabilityKind::BatteryLow, None),
        CharacteristicType::ContactSensorState => (CapabilityKind::Contact, None),
        CharacteristicType::LeakDetected => (CapabilityKind::MoistureDetected, None),
        CharacteristicType::SmokeDetected => (CapabilityKind::Smoke, None),
        CharacteristicType::CarbonMonoxideDetected => (CapabilityKind::CarbonMonoxide, None),
        CharacteristicType::CarbonDioxideLevel => (CapabilityKind::CarbonDioxide, Some("ppm")),
        CharacteristicType::AirQuality => (CapabilityKind::AirQuality, None),
        CharacteristicType::TargetTemperature => (CapabilityKind::TargetTemperature, Some("°C")),
        CharacteristicType::CurrentPosition | CharacteristicType::TargetPosition => {
            (CapabilityKind::CoverPosition, Some("%"))
        }
        CharacteristicType::RotationSpeed => (CapabilityKind::FanPercentage, Some("%")),
        CharacteristicType::Active => (CapabilityKind::Fan, None),
        CharacteristicType::LockCurrentState | CharacteristicType::LockTargetState => {
            (CapabilityKind::Lock, None)
        }
        CharacteristicType::ColorTemperature => (CapabilityKind::ColorTemperature, Some("mired")),
        CharacteristicType::Hue => (CapabilityKind::ColorHue, Some("°")),
        CharacteristicType::Saturation => (CapabilityKind::ColorSaturation, Some("%")),
        _ => return None,
    })
}

pub(super) fn observation_from_value(
    kind: &CapabilityKind,
    value: &CharValue,
) -> Option<(CapabilityKind, CapabilityValue, Option<String>)> {
    let boolean = || match value {
        CharValue::Bool(value) => Some(*value),
        CharValue::Uint(value) => Some(*value != 0),
        CharValue::Int(value) => Some(*value != 0),
        _ => None,
    };
    let numeric = || match value {
        CharValue::Float(value) => Some(*value),
        CharValue::Uint(value) => Some(*value as f64),
        CharValue::Int(value) => Some(*value as f64),
        _ => None,
    };
    let capability_value = match kind {
        CapabilityKind::Switch
        | CapabilityKind::Motion
        | CapabilityKind::Occupancy
        | CapabilityKind::BatteryLow
        | CapabilityKind::Contact
        | CapabilityKind::MoistureDetected
        | CapabilityKind::Smoke
        | CapabilityKind::Fan
        | CapabilityKind::Lock => CapabilityValue::Boolean(boolean()?),
        _ => CapabilityValue::Number(numeric()?),
    };
    Some((kind.clone(), capability_value, None))
}

pub(super) fn command_value(
    kind: &CharacteristicType,
    value: CapabilityValue,
) -> Option<CharValue> {
    match (kind, value) {
        (CharacteristicType::On, CapabilityValue::Boolean(value)) => Some(CharValue::Bool(value)),
        (CharacteristicType::Active, CapabilityValue::Boolean(value)) => {
            Some(CharValue::Uint(u64::from(value)))
        }
        (CharacteristicType::LockTargetState, CapabilityValue::Boolean(value)) => {
            Some(CharValue::Uint(u64::from(value)))
        }
        (
            CharacteristicType::Brightness
            | CharacteristicType::TargetPosition
            | CharacteristicType::ColorTemperature,
            CapabilityValue::Number(value),
        ) => Some(CharValue::Uint(value.max(0.0).round() as u64)),
        (
            CharacteristicType::TargetTemperature
            | CharacteristicType::RotationSpeed
            | CharacteristicType::Hue
            | CharacteristicType::Saturation,
            CapabilityValue::Number(value),
        ) if value.is_finite() => Some(CharValue::Float(value)),
        _ => None,
    }
}

pub(super) fn accessory_address(accessory_id: &str, aid: u64) -> String {
    format!("homekit:{accessory_id}:{aid}")
}

pub(super) fn command_key(address: &str, kind: &CapabilityKind) -> String {
    format!("{address}:{kind:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_homekit_sensor_and_control_values_into_core_capabilities() {
        assert_eq!(
            observation(
                &CharacteristicType::CurrentTemperature,
                Some(&CharValue::Float(22.25))
            ),
            Some((
                CapabilityKind::Temperature,
                CapabilityValue::Number(22.25),
                Some("°C".into())
            ))
        );
        assert_eq!(
            command_value(
                &CharacteristicType::LockTargetState,
                CapabilityValue::Boolean(true)
            ),
            Some(CharValue::Uint(1))
        );
    }

    #[test]
    fn rejects_characteristics_that_are_protocol_metadata_only() {
        assert!(
            observation(
                &CharacteristicType::SerialNumber,
                Some(&CharValue::Str("123".into()))
            )
            .is_none()
        );
    }
}

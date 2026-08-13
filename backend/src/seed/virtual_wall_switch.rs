use uuid::Uuid;

use crate::domain::{
    ButtonConfiguration, CapabilityKind, CapabilityValue, Device, DeviceMetadata, LightColor,
};

use super::cap;

pub(super) fn build(room_id: Uuid, name: &str) -> Device {
    let mut capabilities = (1..=4)
        .map(|index| {
            cap(
                CapabilityKind::SwitchChannel,
                &format!("Relay {index}"),
                CapabilityValue::Boolean(false),
                None,
                true,
            )
        })
        .collect::<Vec<_>>();
    capabilities.push(cap(
        CapabilityKind::ButtonConfiguration,
        "Button feedback",
        CapabilityValue::ButtonConfiguration(ButtonConfiguration {
            haptic_duration_ms: 80,
            backlight_on_color: LightColor {
                hue: 215.0,
                saturation: 75.0,
                brightness: 70.0,
                kelvin: 3_500,
            },
            backlight_off_color: LightColor {
                hue: 215.0,
                saturation: 35.0,
                brightness: 8.0,
                kelvin: 3_500,
            },
        }),
        None,
        true,
    ));
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room_id),
        name: name.into(),
        available: true,
        capabilities,
        metadata: DeviceMetadata::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_four_relays_and_atomic_button_feedback() {
        let device = build(Uuid::new_v4(), "Wall switch");
        assert_eq!(
            device
                .capabilities
                .iter()
                .filter(|capability| capability.kind == CapabilityKind::SwitchChannel)
                .count(),
            4
        );
        assert!(device.capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::ButtonConfiguration
                && matches!(capability.value, CapabilityValue::ButtonConfiguration(_))
        }));
    }
}

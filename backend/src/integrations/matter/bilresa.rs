use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) const PRODUCT_ID: u16 = 0x8000;

#[derive(Clone, Copy)]
enum Control {
    Clockwise,
    Counterclockwise,
    Button,
}

pub(super) fn apply(
    product_id: Option<u16>,
    endpoint: u16,
    mut observation: ObservedCapability,
) -> ObservedCapability {
    if product_id != Some(PRODUCT_ID) || observation.kind != CapabilityKind::ButtonEvent {
        return observation;
    }
    let Some((channel, control)) = control(endpoint) else {
        return observation;
    };
    match control {
        Control::Button => {
            observation.name = Some(format!("Channel {channel} button"));
        }
        direction => {
            observation.name = Some(format!("Channel {channel} dial"));
            observation.kind = CapabilityKind::DimmerEvent;
            observation.options.clear();
            if let CapabilityValue::Text(event) = &observation.value {
                observation.value = CapabilityValue::Text(rotation_event(direction, event));
            }
        }
    }
    observation
}

fn control(endpoint: u16) -> Option<(u16, Control)> {
    let channel = endpoint.checked_sub(1)?.checked_div(3)? + 1;
    if !(1..=3).contains(&channel) {
        return None;
    }
    let control = match endpoint % 3 {
        1 => Control::Clockwise,
        2 => Control::Counterclockwise,
        0 => Control::Button,
        _ => return None,
    };
    Some((channel, control))
}

fn rotation_event(direction: Control, event: &str) -> String {
    if event == "idle" {
        return event.into();
    }
    let direction = match direction {
        Control::Clockwise => "clockwise",
        Control::Counterclockwise => "counterclockwise",
        Control::Button => return event.into(),
    };
    let count = match event {
        "press" => Some("1"),
        "double_press" => Some("2"),
        "triple_press" => Some("3"),
        event => event.strip_prefix("multi_press_"),
    };
    count
        .map(|count| format!("{direction}_{count}"))
        .unwrap_or_else(|| format!("{direction}_{event}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(value: &str) -> ObservedCapability {
        ObservedCapability {
            name: Some("Button 1".into()),
            kind: CapabilityKind::ButtonEvent,
            value: CapabilityValue::Text(value.into()),
            unit: None,
            writable: false,
            options: vec!["press".into(), "double_press".into()],
        }
    }

    #[test]
    fn combines_each_direction_into_one_typed_dial_per_channel() {
        let clockwise = apply(Some(PRODUCT_ID), 4, event("double_press"));
        let counterclockwise = apply(Some(PRODUCT_ID), 5, event("multi_press_12"));

        assert_eq!(clockwise.kind, CapabilityKind::DimmerEvent);
        assert_eq!(clockwise.name.as_deref(), Some("Channel 2 dial"));
        assert_eq!(clockwise.value, CapabilityValue::Text("clockwise_2".into()));
        assert_eq!(counterclockwise.name, clockwise.name);
        assert_eq!(
            counterclockwise.value,
            CapabilityValue::Text("counterclockwise_12".into())
        );
        assert!(counterclockwise.options.is_empty());
    }

    #[test]
    fn models_the_centre_press_separately_for_each_channel() {
        let button = apply(Some(PRODUCT_ID), 9, event("triple_press"));

        assert_eq!(button.kind, CapabilityKind::ButtonEvent);
        assert_eq!(button.name.as_deref(), Some("Channel 3 button"));
        assert_eq!(button.value, CapabilityValue::Text("triple_press".into()));
    }

    #[test]
    fn leaves_other_products_and_endpoints_unchanged() {
        for observation in [
            apply(Some(0x1234), 1, event("press")),
            apply(Some(PRODUCT_ID), 10, event("press")),
        ] {
            assert_eq!(observation.kind, CapabilityKind::ButtonEvent);
            assert_eq!(observation.name.as_deref(), Some("Button 1"));
            assert_eq!(observation.value, CapabilityValue::Text("press".into()));
        }
    }
}

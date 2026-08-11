use matter_codec::{Tag, Value};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const SWITCH_CLUSTER: u32 = 0x003B;
const NUMBER_OF_POSITIONS: u32 = 0x0000;
const SWITCH_LATCHED: u32 = 0x0000;
const LONG_PRESS: u32 = 0x0002;
const LONG_RELEASE: u32 = 0x0004;
const MULTI_PRESS_COMPLETE: u32 = 0x0006;

pub(super) fn attribute(
    endpoint: u16,
    cluster: u32,
    attribute: u32,
    value: &Value,
) -> Option<ObservedCapability> {
    if cluster != SWITCH_CLUSTER || attribute != NUMBER_OF_POSITIONS {
        return None;
    }
    let Value::Uint(positions) = value else {
        return None;
    };
    if !(1..=16).contains(positions) {
        return None;
    }
    Some(observation(endpoint, "idle"))
}

pub(super) fn event(
    endpoint: u16,
    cluster: u32,
    event: u32,
    value: &Value,
) -> Option<ObservedCapability> {
    if cluster != SWITCH_CLUSTER {
        return None;
    }
    let event = match event {
        SWITCH_LATCHED => format!("position_{}", context_uint(value, 0)?),
        LONG_PRESS => "long_press".to_owned(),
        LONG_RELEASE => "long_release".to_owned(),
        MULTI_PRESS_COMPLETE => press_name(context_uint(value, 1)?),
        _ => return None,
    };
    Some(observation(endpoint, &event))
}

fn observation(endpoint: u16, event: &str) -> ObservedCapability {
    ObservedCapability {
        name: Some(format!("Button {endpoint}")),
        kind: CapabilityKind::ButtonEvent,
        value: CapabilityValue::Text(event.to_owned()),
        unit: None,
        writable: false,
        options: [
            "press",
            "double_press",
            "triple_press",
            "long_press",
            "long_release",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    }
}

fn context_uint(value: &Value, field: u8) -> Option<u64> {
    let Value::Structure(fields) = value else {
        return None;
    };
    fields.iter().find_map(|(tag, value)| {
        (*tag == Tag::Context(field))
            .then_some(value)
            .and_then(|value| {
                if let Value::Uint(value) = value {
                    Some(*value)
                } else {
                    None
                }
            })
    })
}

fn press_name(count: u64) -> String {
    match count {
        1 => "press".to_owned(),
        2 => "double_press".to_owned(),
        3 => "triple_press".to_owned(),
        count => format!("multi_press_{count}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_one_named_event_capability_per_switch_endpoint() {
        let observed = attribute(2, SWITCH_CLUSTER, NUMBER_OF_POSITIONS, &Value::Uint(2))
            .expect("switch capability");

        assert_eq!(observed.name.as_deref(), Some("Button 2"));
        assert_eq!(observed.kind, CapabilityKind::ButtonEvent);
        assert_eq!(observed.value, CapabilityValue::Text("idle".into()));
    }

    #[test]
    fn maps_final_press_events_without_emitting_intermediate_phases() {
        let payload = Value::Structure(vec![
            (Tag::Context(0), Value::Uint(1)),
            (Tag::Context(1), Value::Uint(2)),
        ]);
        let observed =
            event(1, SWITCH_CLUSTER, MULTI_PRESS_COMPLETE, &payload).expect("completed press");

        assert_eq!(observed.name.as_deref(), Some("Button 1"));
        assert_eq!(observed.value, CapabilityValue::Text("double_press".into()));
        assert!(event(1, SWITCH_CLUSTER, 0x0001, &payload).is_none());
        assert!(event(1, SWITCH_CLUSTER, 0x0003, &payload).is_none());
        assert!(event(1, SWITCH_CLUSTER, 0x0005, &payload).is_none());
    }

    #[test]
    fn maps_long_press_lifecycle() {
        let payload = Value::Structure(vec![(Tag::Context(0), Value::Uint(1))]);

        assert_eq!(
            event(2, SWITCH_CLUSTER, LONG_PRESS, &payload)
                .expect("long press")
                .value,
            CapabilityValue::Text("long_press".into())
        );
        assert_eq!(
            event(2, SWITCH_CLUSTER, LONG_RELEASE, &payload)
                .expect("long release")
                .value,
            CapabilityValue::Text("long_release".into())
        );
    }
}

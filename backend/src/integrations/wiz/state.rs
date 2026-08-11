use super::{address, color::rgb_to_hsv};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct ComponentBatch {
    pub address: String,
    pub name: String,
    pub observations: Vec<ObservedCapability>,
}

pub(super) fn map(id: &str, name: &str, pilot: &Value) -> ComponentBatch {
    let mut observations = vec![
        observation(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(pilot.get("state").and_then(Value::as_bool).unwrap_or(false)),
            None,
            true,
            vec![],
        ),
        observation(
            "Brightness",
            CapabilityKind::Brightness,
            CapabilityValue::Number(pilot.get("dimming").and_then(Value::as_f64).unwrap_or(0.0)),
            Some("%"),
            true,
            vec![],
        ),
    ];
    add_temperature(pilot, &mut observations);
    add_color(pilot, &mut observations);
    add_scene(pilot, &mut observations);
    add_signal(pilot, &mut observations);
    ComponentBatch {
        address: address(id),
        name: name.into(),
        observations,
    }
}

fn add_temperature(pilot: &Value, observations: &mut Vec<ObservedCapability>) {
    if let Some(kelvin) = pilot
        .get("temp")
        .and_then(Value::as_f64)
        .filter(|value| *value > 0.0)
    {
        observations.push(observation(
            "Colour temperature",
            CapabilityKind::ColorTemperature,
            CapabilityValue::Number((1_000_000.0 / kelvin).clamp(153.0, 500.0)),
            Some("mired"),
            true,
            vec![],
        ));
    }
}

fn add_color(pilot: &Value, observations: &mut Vec<ObservedCapability>) {
    if let Some(rgb) = rgb(pilot) {
        let (hue, saturation) = rgb_to_hsv(rgb);
        observations.push(observation(
            "Hue",
            CapabilityKind::ColorHue,
            CapabilityValue::Number(hue),
            Some("°"),
            true,
            vec![],
        ));
        observations.push(observation(
            "Saturation",
            CapabilityKind::ColorSaturation,
            CapabilityValue::Number(saturation),
            Some("%"),
            true,
            vec![],
        ));
    }
}

fn add_scene(pilot: &Value, observations: &mut Vec<ObservedCapability>) {
    if let Some(scene) = pilot
        .get("sceneId")
        .and_then(Value::as_i64)
        .and_then(scene_name)
    {
        observations.push(observation(
            "Scene",
            CapabilityKind::Effect,
            CapabilityValue::Text(scene.into()),
            None,
            true,
            scenes().iter().map(|(_, name)| (*name).into()).collect(),
        ));
    }
}

fn add_signal(pilot: &Value, observations: &mut Vec<ObservedCapability>) {
    if let Some(rssi) = pilot.get("rssi").and_then(Value::as_f64) {
        observations.push(observation(
            "Signal",
            CapabilityKind::SignalStrength,
            CapabilityValue::Number(rssi),
            Some("dBm"),
            false,
            vec![],
        ));
    }
}

pub(super) fn rgb(pilot: &Value) -> Option<[u8; 3]> {
    Some([
        u8::try_from(pilot.get("r")?.as_u64()?).ok()?,
        u8::try_from(pilot.get("g")?.as_u64()?).ok()?,
        u8::try_from(pilot.get("b")?.as_u64()?).ok()?,
    ])
}

pub(super) fn scenes() -> &'static [(i64, &'static str)] {
    &[
        (1, "Ocean"),
        (2, "Romance"),
        (3, "Sunset"),
        (4, "Party"),
        (5, "Fireplace"),
        (6, "Cozy"),
        (7, "Forest"),
        (8, "Pastel Colors"),
        (9, "Wake Up"),
        (10, "Bedtime"),
        (11, "Warm White"),
        (12, "Daylight"),
        (13, "Cool White"),
        (14, "Night Light"),
        (15, "Focus"),
        (16, "Relax"),
        (17, "True Colors"),
        (18, "TV Time"),
        (19, "Plant Growth"),
        (20, "Spring"),
        (21, "Summer"),
        (22, "Fall"),
        (23, "Deep Dive"),
        (24, "Jungle"),
        (25, "Mojito"),
        (26, "Club"),
        (27, "Christmas"),
        (28, "Halloween"),
        (29, "Candlelight"),
        (30, "Golden White"),
        (31, "Pulse"),
        (32, "Steampunk"),
    ]
}
pub(super) fn scene_name(id: i64) -> Option<&'static str> {
    scenes()
        .iter()
        .find(|(candidate, _)| *candidate == id)
        .map(|(_, name)| *name)
}

fn observation(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_local_pilot_state_to_rich_light_capabilities() {
        let batch = map(
            "floor",
            "Floor lamp",
            &serde_json::json!({"state":true,"dimming":60,"temp":4000,"r":255,"g":0,"b":0,"sceneId":18,"rssi":-55}),
        );
        assert!(
            batch
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::ColorTemperature)
        );
        assert!(
            batch
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::Effect
                    && value.value == CapabilityValue::Text("TV Time".into()))
        );
    }
}

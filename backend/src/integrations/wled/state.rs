use super::{WledSnapshot, address, color::rgb_to_hsv};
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

pub(super) fn map(id: &str, name: &str, snapshot: &WledSnapshot) -> Vec<ComponentBatch> {
    let mut batches = vec![controller_batch(id, name, snapshot)];
    if let Some(segments) = snapshot.state.get("seg").and_then(Value::as_array) {
        batches.extend(
            segments
                .iter()
                .filter_map(|segment| segment_batch(id, name, segment, snapshot)),
        );
    }
    batches
}

fn controller_batch(id: &str, name: &str, snapshot: &WledSnapshot) -> ComponentBatch {
    ComponentBatch {
        address: address(id, "controller"),
        name: name.into(),
        observations: controller_observations(snapshot),
    }
}

fn controller_observations(snapshot: &WledSnapshot) -> Vec<ObservedCapability> {
    let state = &snapshot.state;
    let info = &snapshot.info;
    let mut observations = vec![
        observation(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(state.get("on").and_then(Value::as_bool).unwrap_or(false)),
            None,
            true,
            vec![],
        ),
        observation(
            "Brightness",
            CapabilityKind::Brightness,
            CapabilityValue::Number(percent(state.get("bri"))),
            Some("%"),
            true,
            vec![],
        ),
    ];
    let preset_options = std::iter::once("None".to_owned())
        .chain(snapshot.presets.iter().map(|(_, name)| name.clone()))
        .collect::<Vec<_>>();
    let preset_id = state.get("ps").and_then(Value::as_i64).unwrap_or(-1);
    let preset = snapshot
        .presets
        .iter()
        .find(|(id, _)| *id == preset_id)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| "None".into());
    observations.push(observation(
        "Preset",
        CapabilityKind::Enumeration,
        CapabilityValue::Text(preset),
        None,
        true,
        preset_options,
    ));
    add_number(
        info.pointer("/uptime"),
        "Uptime",
        CapabilityKind::Uptime,
        "s",
        &mut observations,
    );
    add_number(
        info.pointer("/wifi/signal"),
        "Signal",
        CapabilityKind::SignalStrength,
        "%",
        &mut observations,
    );
    add_number(
        info.pointer("/leds/pwr"),
        "LED current",
        CapabilityKind::Current,
        "mA",
        &mut observations,
    );
    if let Some(ip) = info.pointer("/wifi/ip").and_then(Value::as_str) {
        observations.push(observation(
            "IP address",
            CapabilityKind::Text,
            CapabilityValue::Text(ip.into()),
            None,
            false,
            vec![],
        ));
    }
    observations
}

fn segment_batch(
    id: &str,
    controller_name: &str,
    segment: &Value,
    snapshot: &WledSnapshot,
) -> Option<ComponentBatch> {
    let segment_id = segment.get("id")?.as_u64()?;
    let name = segment
        .get("n")
        .and_then(Value::as_str)
        .filter(|name| !name.trim().is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("{controller_name} · Segment {}", segment_id + 1));
    Some(ComponentBatch {
        address: address(id, &format!("segment:{segment_id}")),
        name,
        observations: segment_observations(segment, snapshot),
    })
}

fn segment_observations(segment: &Value, snapshot: &WledSnapshot) -> Vec<ObservedCapability> {
    let mut observations = vec![
        observation(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(segment.get("on").and_then(Value::as_bool).unwrap_or(true)),
            None,
            true,
            vec![],
        ),
        observation(
            "Brightness",
            CapabilityKind::Brightness,
            CapabilityValue::Number(percent(segment.get("bri"))),
            Some("%"),
            true,
            vec![],
        ),
    ];
    let effect = catalogue_value(segment, "fx", &snapshot.effects);
    observations.push(observation(
        "Effect",
        CapabilityKind::Effect,
        CapabilityValue::Text(effect),
        None,
        true,
        snapshot.effects.clone(),
    ));
    let palette = catalogue_value(segment, "pal", &snapshot.palettes);
    observations.push(observation(
        "Palette",
        CapabilityKind::Enumeration,
        CapabilityValue::Text(palette),
        None,
        true,
        snapshot.palettes.clone(),
    ));
    add_colour(segment, &mut observations);
    if let Some(length) = segment_length(segment) {
        observations.push(observation(
            "LEDs",
            CapabilityKind::Count,
            CapabilityValue::Number(length),
            None,
            false,
            vec![],
        ));
    }
    observations
}

fn catalogue_value(segment: &Value, key: &str, catalogue: &[String]) -> String {
    let index = segment.get(key).and_then(Value::as_u64).unwrap_or(0) as usize;
    catalogue
        .get(index)
        .cloned()
        .unwrap_or_else(|| index.to_string())
}

fn add_colour(segment: &Value, observations: &mut Vec<ObservedCapability>) {
    let Some(rgb) = first_color(segment) else {
        return;
    };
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

fn segment_length(segment: &Value) -> Option<f64> {
    segment
        .get("len")
        .and_then(Value::as_f64)
        .or_else(|| Some(segment.get("stop")?.as_f64()? - segment.get("start")?.as_f64()?))
}

pub(super) fn first_color(segment: &Value) -> Option<[u8; 3]> {
    let values = segment.get("col")?.as_array()?.first()?.as_array()?;
    Some([
        u8::try_from(values.first()?.as_u64()?).ok()?,
        u8::try_from(values.get(1)?.as_u64()?).ok()?,
        u8::try_from(values.get(2)?.as_u64()?).ok()?,
    ])
}

fn percent(value: Option<&Value>) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(0.0) / 255.0 * 100.0
}

fn add_number(
    value: Option<&Value>,
    name: &str,
    kind: CapabilityKind,
    unit: &str,
    observations: &mut Vec<ObservedCapability>,
) {
    if let Some(value) = value.and_then(Value::as_f64) {
        observations.push(observation(
            name,
            kind,
            CapabilityValue::Number(value),
            Some(unit),
            false,
            vec![],
        ));
    }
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
    fn maps_controller_segments_catalogues_and_colour() {
        let snapshot = WledSnapshot {
            state: serde_json::json!({"on":true,"bri":128,"ps":1,"seg":[{"id":0,"n":"TV","on":true,"bri":64,"col":[[255,0,0]],"fx":1,"pal":1,"start":0,"stop":30}]}),
            info: serde_json::json!({"ver":"0.15.0","uptime":123,"wifi":{"signal":88,"ip":"10.0.0.60"},"leds":{"pwr":420}}),
            effects: vec!["Solid".into(), "Breathe".into()],
            palettes: vec!["Default".into(), "Party".into()],
            presets: vec![(1, "Movie".into())],
        };
        let batches = map("tv", "TV backlight", &snapshot);
        assert_eq!(batches.len(), 2);
        assert!(
            batches[0]
                .observations
                .iter()
                .any(|item| item.name.as_deref() == Some("Preset")
                    && item.value == CapabilityValue::Text("Movie".into()))
        );
        assert!(
            batches[1]
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::Effect && item.options.len() == 2)
        );
        assert!(
            batches[1]
                .observations
                .iter()
                .any(|item| item.kind == CapabilityKind::ColorHue
                    && item.value == CapabilityValue::Number(0.0))
        );
    }
}

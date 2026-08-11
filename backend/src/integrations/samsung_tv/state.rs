use super::SamsungTvDevice;
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) fn observations(device: &SamsungTvDevice) -> Vec<ObservedCapability> {
    let mut values = base_observations(device);
    append_metadata(&mut values, device);
    values
}

fn base_observations(device: &SamsungTvDevice) -> Vec<ObservedCapability> {
    vec![
        observed(
            "Available",
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(true),
            false,
            None,
            vec![],
        ),
        observed(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(device.power_on),
            true,
            None,
            vec![],
        ),
        observed(
            "Playback",
            CapabilityKind::MediaState,
            CapabilityValue::Text(if device.power_on { "playing" } else { "off" }.into()),
            true,
            None,
            ["play", "pause", "stop", "previous", "next"]
                .map(str::to_owned)
                .into(),
        ),
        observed(
            "Source",
            CapabilityKind::MediaSource,
            CapabilityValue::Text("Unknown".into()),
            true,
            None,
            std::iter::once("Unknown".into())
                .chain(["TV".into(), "HDMI".into()])
                .chain(device.apps.iter().map(|app| app.name.clone()))
                .collect(),
        ),
        observed(
            "Remote",
            CapabilityKind::RemoteCommand,
            CapabilityValue::Text("idle".into()),
            true,
            None,
            remote_options(),
        ),
        observed(
            "Remote authorization",
            CapabilityKind::Text,
            CapabilityValue::Text(
                if device.authorized {
                    "approved"
                } else {
                    "required"
                }
                .into(),
            ),
            false,
            None,
            vec![],
        ),
    ]
}

fn append_metadata(values: &mut Vec<ObservedCapability>, device: &SamsungTvDevice) {
    optional_text(
        values,
        "Model",
        CapabilityKind::Text,
        device.model.as_deref(),
    );
    optional_text(
        values,
        "Software version",
        CapabilityKind::SettingsRevision,
        device.software_version.as_deref(),
    );
    optional_text(
        values,
        "Network connection",
        CapabilityKind::Text,
        device.network_type.as_deref(),
    );
    optional_text(
        values,
        "Resolution",
        CapabilityKind::Text,
        device.resolution.as_deref(),
    );
}

fn remote_options() -> Vec<String> {
    [
        "home",
        "menu",
        "source",
        "guide",
        "tools",
        "info",
        "up",
        "down",
        "left",
        "right",
        "select",
        "back",
        "exit",
        "channel_up",
        "channel_down",
        "previous_channel",
        "volume_up",
        "volume_down",
        "mute",
        "play",
        "pause",
        "stop",
        "rewind",
        "fast_forward",
        "red",
        "green",
        "yellow",
        "blue",
        "power_on",
        "power_off",
    ]
    .map(str::to_owned)
    .into()
}

fn optional_text(
    values: &mut Vec<ObservedCapability>,
    name: &str,
    kind: CapabilityKind,
    value: Option<&str>,
) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        values.push(observed(
            name,
            kind,
            CapabilityValue::Text(value.into()),
            false,
            None,
            vec![],
        ));
    }
}

fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    writable: bool,
    unit: Option<&str>,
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
    use crate::integrations::samsung_tv::SamsungTvApp;

    fn device() -> SamsungTvDevice {
        SamsungTvDevice {
            id: "tv".into(),
            name: "TV".into(),
            host: "10.0.0.42".into(),
            port: 8002,
            mac: None,
            model: Some("QN90".into()),
            software_version: Some("1402".into()),
            network_type: Some("wired".into()),
            resolution: Some("3840x2160".into()),
            frame_tv: false,
            power_on: true,
            authorized: true,
            apps: vec![SamsungTvApp {
                id: "netflix".into(),
                name: "Netflix".into(),
            }],
        }
    }

    #[test]
    fn maps_media_apps_and_the_extended_remote_contract() {
        let values = observations(&device());
        let source = values
            .iter()
            .find(|value| value.kind == CapabilityKind::MediaSource)
            .expect("source");
        assert!(source.options.contains(&"Netflix".into()));
        let remote = values
            .iter()
            .find(|value| value.kind == CapabilityKind::RemoteCommand)
            .expect("remote");
        for command in ["guide", "channel_up", "red", "fast_forward"] {
            assert!(remote.options.contains(&command.into()));
        }
        assert!(
            values
                .iter()
                .any(|value| value.name.as_deref() == Some("Resolution"))
        );
    }
}

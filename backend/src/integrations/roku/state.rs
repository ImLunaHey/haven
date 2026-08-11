use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::RokuSnapshot;

pub(super) fn observations(snapshot: &RokuSnapshot) -> Vec<ObservedCapability> {
    let mut values = vec![
        observed(
            "Available",
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(true),
            false,
            vec![],
        ),
        observed(
            "Power",
            CapabilityKind::Switch,
            CapabilityValue::Boolean(snapshot.power_on),
            true,
            vec![],
        ),
        observed(
            "Playback",
            CapabilityKind::MediaState,
            CapabilityValue::Text(snapshot.playback.clone()),
            true,
            vec![
                "play".into(),
                "pause".into(),
                "stop".into(),
                "previous".into(),
                "next".into(),
            ],
        ),
        observed(
            "Application",
            CapabilityKind::MediaSource,
            CapabilityValue::Text(
                snapshot
                    .active_app
                    .as_ref()
                    .map(|app| app.name.clone())
                    .unwrap_or_else(|| "Home".into()),
            ),
            true,
            std::iter::once("Home".into())
                .chain(snapshot.apps.iter().map(|app| app.name.clone()))
                .collect(),
        ),
        observed(
            "Remote",
            CapabilityKind::RemoteCommand,
            CapabilityValue::Text("idle".into()),
            true,
            remote_options(),
        ),
    ];
    if let Some(position) = snapshot.position_seconds {
        values.push(observed(
            "Position",
            CapabilityKind::MediaPosition,
            CapabilityValue::Number(position as f64),
            false,
            vec![],
        ));
    }
    if let Some(duration) = snapshot.duration_seconds {
        values.push(observed(
            "Duration",
            CapabilityKind::Duration,
            CapabilityValue::Number(duration as f64),
            false,
            vec![],
        ));
    }
    if let Some(version) = &snapshot.software_version {
        values.push(observed(
            "Software version",
            CapabilityKind::SettingsRevision,
            CapabilityValue::Text(version.clone()),
            false,
            vec![],
        ));
    }
    if let Some(network) = &snapshot.network_type {
        values.push(observed(
            "Network connection",
            CapabilityKind::Text,
            CapabilityValue::Text(network.clone()),
            false,
            vec![],
        ));
    }
    if snapshot.supports_volume {
        values.push(observed(
            "Volume buttons",
            CapabilityKind::Text,
            CapabilityValue::Text("available".into()),
            false,
            vec![],
        ));
    }
    if snapshot.supports_power {
        values.push(observed(
            "TV power passthrough",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(true),
            false,
            vec![],
        ));
    }
    values
}

fn remote_options() -> Vec<String> {
    [
        "home",
        "back",
        "up",
        "down",
        "left",
        "right",
        "select",
        "info",
        "replay",
        "volume_up",
        "volume_down",
        "mute",
        "power_on",
        "power_off",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: None,
        writable,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::roku::{RokuApp, RokuSnapshot};

    #[test]
    fn exposes_apps_and_complete_remote_controls() {
        let snapshot = RokuSnapshot {
            device_id: "roku".into(),
            name: "TV".into(),
            manufacturer: "Roku".into(),
            model: None,
            software_version: None,
            network_type: None,
            supports_power: true,
            supports_volume: true,
            power_on: true,
            playback: "playing".into(),
            active_app: Some(RokuApp {
                id: "12".into(),
                name: "Netflix".into(),
            }),
            apps: vec![RokuApp {
                id: "12".into(),
                name: "Netflix".into(),
            }],
            position_seconds: None,
            duration_seconds: None,
        };
        let values = observations(&snapshot);
        let remote = values
            .iter()
            .find(|item| item.kind == CapabilityKind::RemoteCommand)
            .expect("remote");
        assert!(remote.options.contains(&"select".into()));
        assert!(remote.options.contains(&"volume_up".into()));
        let app = values
            .iter()
            .find(|item| item.kind == CapabilityKind::MediaSource)
            .expect("app");
        assert_eq!(app.options, ["Home", "Netflix"]);
    }
}

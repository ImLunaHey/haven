use anyhow::{Context, Result};
use quick_xml::de::from_str;
use serde::Deserialize;

use super::{RokuApp, RokuSnapshot};

#[derive(Debug, Deserialize)]
#[serde(rename = "device-info")]
struct DeviceInfo {
    #[serde(rename = "device-id")]
    device_id: Option<String>,
    #[serde(rename = "friendly-device-name")]
    friendly_name: Option<String>,
    #[serde(rename = "user-device-name")]
    user_name: Option<String>,
    #[serde(rename = "vendor-name")]
    vendor: Option<String>,
    #[serde(rename = "model-name")]
    model: Option<String>,
    #[serde(rename = "software-version")]
    software_version: Option<String>,
    #[serde(rename = "power-mode")]
    power_mode: Option<String>,
    #[serde(rename = "network-type")]
    network_type: Option<String>,
    #[serde(rename = "supports-tv-power-control", default)]
    supports_power: bool,
    #[serde(rename = "supports-audio-volume-control", default)]
    supports_volume: bool,
}

#[derive(Debug, Deserialize)]
struct Apps {
    #[serde(rename = "app", default)]
    apps: Vec<App>,
}

#[derive(Debug, Deserialize)]
struct ActiveApp {
    app: Option<App>,
}

#[derive(Debug, Deserialize)]
struct App {
    #[serde(rename = "@id")]
    id: String,
    #[serde(rename = "$text")]
    name: String,
}

#[derive(Debug, Deserialize)]
struct Player {
    #[serde(rename = "@state")]
    state: Option<String>,
    #[serde(default)]
    position: Option<u64>,
    #[serde(default)]
    runtime: Option<u64>,
}

pub(super) fn parse(
    device_xml: &str,
    apps_xml: &str,
    active_xml: &str,
    player_xml: Option<&str>,
) -> Result<RokuSnapshot> {
    let info: DeviceInfo = from_str(device_xml).context("invalid Roku device-info XML")?;
    let apps: Apps = from_str(apps_xml).context("invalid Roku apps XML")?;
    let active: ActiveApp = from_str(active_xml).context("invalid Roku active-app XML")?;
    let player = player_xml.and_then(|xml| from_str::<Player>(xml).ok());
    let power_on = !info.power_mode.as_deref().is_some_and(|value| {
        value.eq_ignore_ascii_case("poweroff") || value.eq_ignore_ascii_case("headless")
    });
    let active_app = active.app.map(|app| RokuApp {
        id: app.id,
        name: app.name,
    });
    let playback = if !power_on {
        "off".into()
    } else if let Some(state) = player.as_ref().and_then(|player| player.state.as_deref()) {
        match state.to_ascii_lowercase().as_str() {
            "play" => "playing",
            "pause" => "paused",
            "buffer" => "buffering",
            _ => "idle",
        }
        .into()
    } else if active_app.as_ref().is_some_and(|app| app.name != "Roku") {
        "on".into()
    } else {
        "idle".into()
    };
    Ok(RokuSnapshot {
        device_id: info.device_id.unwrap_or_default(),
        name: info
            .user_name
            .or(info.friendly_name)
            .unwrap_or_else(|| "Roku".into()),
        manufacturer: info.vendor.unwrap_or_else(|| "Roku".into()),
        model: info.model,
        software_version: info.software_version,
        network_type: info.network_type,
        supports_power: info.supports_power,
        supports_volume: info.supports_volume,
        power_on,
        playback,
        active_app,
        apps: apps
            .apps
            .into_iter()
            .filter(|app| !app.id.trim().is_empty() && !app.name.trim().is_empty())
            .map(|app| RokuApp {
                id: app.id,
                name: app.name,
            })
            .collect(),
        position_seconds: player.as_ref().and_then(|value| value.position),
        duration_seconds: player.as_ref().and_then(|value| value.runtime),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_identity_apps_power_and_playback() {
        let snapshot = parse(
            r#"<device-info><device-id>roku-1</device-id><user-device-name>Lounge Roku</user-device-name><vendor-name>Roku</vendor-name><model-name>Ultra</model-name><software-version>15.0</software-version><power-mode>PowerOn</power-mode><network-type>wifi</network-type><supports-tv-power-control>true</supports-tv-power-control><supports-audio-volume-control>true</supports-audio-volume-control></device-info>"#,
            r#"<apps><app id="12">Netflix</app><app id="13">YouTube</app></apps>"#,
            r#"<active-app><app id="12">Netflix</app></active-app>"#,
            Some(r#"<player state="play"><position>42</position><runtime>600</runtime></player>"#),
        ).expect("snapshot");
        assert_eq!(snapshot.name, "Lounge Roku");
        assert_eq!(snapshot.playback, "playing");
        assert_eq!(snapshot.active_app.expect("app").name, "Netflix");
        assert_eq!(snapshot.apps.len(), 2);
        assert!(snapshot.supports_volume);
    }
}

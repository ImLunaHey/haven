use anyhow::Result;

use crate::domain::{CapabilityKind, CapabilityValue};

use super::{RokuDevice, RokuSnapshot, client};

pub(super) async fn execute(
    client_http: &reqwest::Client,
    device: &RokuDevice,
    snapshot: &RokuSnapshot,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    match kind {
        CapabilityKind::Switch => {
            key(
                client_http,
                device,
                if boolean(value)? {
                    "PowerOn"
                } else {
                    "PowerOff"
                },
            )
            .await
        }
        CapabilityKind::MediaSource => {
            let source = text(value)?;
            if source.eq_ignore_ascii_case("home") {
                key(client_http, device, "Home").await
            } else {
                let app = snapshot
                    .apps
                    .iter()
                    .find(|app| app.name.eq_ignore_ascii_case(source) || app.id == source)
                    .ok_or_else(|| anyhow::anyhow!("unknown Roku application"))?;
                client::post(client_http, device, &format!("launch/{}", app.id)).await
            }
        }
        CapabilityKind::MediaState => key(client_http, device, media_key(text(value)?)?).await,
        CapabilityKind::RemoteCommand => key(client_http, device, remote_key(text(value)?)?).await,
        _ => anyhow::bail!("unsupported Roku capability command"),
    }
}

async fn key(client_http: &reqwest::Client, device: &RokuDevice, key: &str) -> Result<()> {
    client::post(client_http, device, &format!("keypress/{key}")).await
}

fn media_key(value: &str) -> Result<&'static str> {
    match value.to_ascii_lowercase().as_str() {
        "play" | "pause" | "resume" => Ok("Play"),
        "stop" => Ok("Home"),
        "previous" => Ok("Rev"),
        "next" => Ok("Fwd"),
        _ => anyhow::bail!("unsupported Roku media command"),
    }
}

fn remote_key(value: &str) -> Result<&'static str> {
    match value.to_ascii_lowercase().as_str() {
        "home" => Ok("Home"),
        "back" => Ok("Back"),
        "up" => Ok("Up"),
        "down" => Ok("Down"),
        "left" => Ok("Left"),
        "right" => Ok("Right"),
        "select" => Ok("Select"),
        "info" => Ok("Info"),
        "replay" => Ok("InstantReplay"),
        "volume_up" => Ok("VolumeUp"),
        "volume_down" => Ok("VolumeDown"),
        "mute" => Ok("VolumeMute"),
        "power_on" => Ok("PowerOn"),
        "power_off" => Ok("PowerOff"),
        _ => anyhow::bail!("unsupported Roku remote command"),
    }
}

fn text(value: &CapabilityValue) -> Result<&str> {
    match value {
        CapabilityValue::Text(value) => Ok(value),
        _ => anyhow::bail!("Roku command requires text"),
    }
}

fn boolean(value: &CapabilityValue) -> Result<bool> {
    match value {
        CapabilityValue::Boolean(value) => Ok(*value),
        _ => anyhow::bail!("Roku power requires a boolean"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_every_consumer_remote_action_to_ecp_keys() {
        assert_eq!(remote_key("select").expect("select"), "Select");
        assert_eq!(remote_key("volume_up").expect("volume"), "VolumeUp");
        assert_eq!(media_key("previous").expect("previous"), "Rev");
        assert!(remote_key("factory_reset").is_err());
    }
}

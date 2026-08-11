use super::{
    SamsungTvDevice,
    websocket::{self, KeyMode},
};
use crate::{
    config::{SamsungTvConfig, WakeOnLanTargetConfig},
    domain::{CapabilityKind, CapabilityValue},
    integrations::wake_on_lan,
};
use anyhow::{Context, Result};

pub(super) async fn execute(
    config: &SamsungTvConfig,
    device: &SamsungTvDevice,
    token: Option<&str>,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<Option<String>> {
    if kind == &CapabilityKind::Switch && boolean(value)? && !device.power_on {
        wake(device).await?;
        return Ok(None);
    }
    let token = token.context("Samsung TV remote authorization is required")?;
    let next_token = match kind {
        CapabilityKind::Switch => power_off(config, device, token, boolean(value)?).await?,
        CapabilityKind::MediaSource => source(config, device, token, text(value)?).await?,
        CapabilityKind::MediaState => {
            send_key(config, device, token, media_key(text(value)?)?).await?
        }
        CapabilityKind::RemoteCommand => {
            send_key(config, device, token, remote_key(text(value)?)?).await?
        }
        _ => anyhow::bail!("unsupported Samsung TV capability command"),
    };
    Ok(Some(next_token))
}

async fn power_off(
    config: &SamsungTvConfig,
    device: &SamsungTvDevice,
    token: &str,
    on: bool,
) -> Result<String> {
    if on {
        return send_key(config, device, token, "KEY_POWERON").await;
    }
    if device.frame_tv {
        websocket::send_keys(
            device,
            token,
            &[
                ("KEY_POWER", KeyMode::Press, 3_000),
                ("KEY_POWER", KeyMode::Release, 0),
            ],
            config.timeout_seconds,
        )
        .await
    } else {
        send_key(config, device, token, "KEY_POWER").await
    }
}

async fn source(
    config: &SamsungTvConfig,
    device: &SamsungTvDevice,
    token: &str,
    value: &str,
) -> Result<String> {
    if value.eq_ignore_ascii_case("tv") {
        return send_key(config, device, token, "KEY_TV").await;
    }
    if value.eq_ignore_ascii_case("hdmi") {
        return send_key(config, device, token, "KEY_HDMI").await;
    }
    let app = device
        .apps
        .iter()
        .find(|app| app.name.eq_ignore_ascii_case(value) || app.id == value)
        .context("unknown Samsung TV application")?;
    websocket::launch_app(device, token, &app.id, config.timeout_seconds).await
}

async fn send_key(
    config: &SamsungTvConfig,
    device: &SamsungTvDevice,
    token: &str,
    key: &str,
) -> Result<String> {
    websocket::send_keys(
        device,
        token,
        &[(key, KeyMode::Click, 0)],
        config.timeout_seconds,
    )
    .await
}

async fn wake(device: &SamsungTvDevice) -> Result<()> {
    let mac = device.mac.as_deref().context(
        "Samsung TV is off and no MAC address is known; add it in Settings to use Wake-on-LAN",
    )?;
    wake_on_lan::wake(&WakeOnLanTargetConfig {
        mac: mac.into(),
        name: device.name.clone(),
        broadcast: "255.255.255.255".into(),
        port: 9,
        ..WakeOnLanTargetConfig::default()
    })
    .await
}

fn media_key(value: &str) -> Result<&'static str> {
    match value.to_ascii_lowercase().as_str() {
        "play" | "resume" => Ok("KEY_PLAY"),
        "pause" => Ok("KEY_PAUSE"),
        "stop" => Ok("KEY_STOP"),
        "previous" => Ok("KEY_CHDOWN"),
        "next" => Ok("KEY_CHUP"),
        _ => anyhow::bail!("unsupported Samsung TV media command"),
    }
}

fn remote_key(value: &str) -> Result<&'static str> {
    match value.to_ascii_lowercase().as_str() {
        "home" => Ok("KEY_HOME"),
        "menu" => Ok("KEY_MENU"),
        "source" => Ok("KEY_SOURCE"),
        "guide" => Ok("KEY_GUIDE"),
        "tools" => Ok("KEY_TOOLS"),
        "info" => Ok("KEY_INFO"),
        "up" => Ok("KEY_UP"),
        "down" => Ok("KEY_DOWN"),
        "left" => Ok("KEY_LEFT"),
        "right" => Ok("KEY_RIGHT"),
        "select" => Ok("KEY_ENTER"),
        "back" => Ok("KEY_RETURN"),
        "exit" => Ok("KEY_EXIT"),
        "channel_up" => Ok("KEY_CHUP"),
        "channel_down" => Ok("KEY_CHDOWN"),
        "previous_channel" => Ok("KEY_PRECH"),
        "volume_up" => Ok("KEY_VOLUP"),
        "volume_down" => Ok("KEY_VOLDOWN"),
        "mute" => Ok("KEY_MUTE"),
        "play" => Ok("KEY_PLAY"),
        "pause" => Ok("KEY_PAUSE"),
        "stop" => Ok("KEY_STOP"),
        "rewind" => Ok("KEY_REWIND"),
        "fast_forward" => Ok("KEY_FF"),
        "red" => Ok("KEY_RED"),
        "green" => Ok("KEY_GREEN"),
        "yellow" => Ok("KEY_YELLOW"),
        "blue" => Ok("KEY_CYAN"),
        "power_on" => Ok("KEY_POWERON"),
        "power_off" => Ok("KEY_POWER"),
        _ => anyhow::bail!("unsupported Samsung TV remote command"),
    }
}

fn text(value: &CapabilityValue) -> Result<&str> {
    match value {
        CapabilityValue::Text(value) => Ok(value),
        _ => anyhow::bail!("Samsung TV command requires text"),
    }
}

fn boolean(value: &CapabilityValue) -> Result<bool> {
    match value {
        CapabilityValue::Boolean(value) => Ok(*value),
        _ => anyhow::bail!("Samsung TV power requires a boolean"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_media_and_extended_remote_actions_to_bounded_keys() {
        assert_eq!(media_key("pause").expect("pause"), "KEY_PAUSE");
        assert_eq!(remote_key("guide").expect("guide"), "KEY_GUIDE");
        assert_eq!(remote_key("blue").expect("blue"), "KEY_CYAN");
        assert!(remote_key("factory_reset").is_err());
    }
}

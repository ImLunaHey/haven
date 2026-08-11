use super::{AppleTvError, AppleTvService};
use crate::domain::{CapabilityKind, CapabilityValue};

impl AppleTvService {
    pub async fn command(
        &self,
        identifier: &str,
        kind: &CapabilityKind,
        value: &CapabilityValue,
    ) -> Result<(), AppleTvError> {
        let (command, value) = match kind {
            CapabilityKind::Switch => (
                if boolean(value)? {
                    "power_on"
                } else {
                    "power_off"
                },
                serde_json::Value::Null,
            ),
            CapabilityKind::MediaState => (media_command(text(value)?)?, serde_json::Value::Null),
            CapabilityKind::RemoteCommand => {
                let command = remote_command(text(value)?)?;
                (command, serde_json::Value::Null)
            }
            CapabilityKind::MediaVolume => ("set_volume", serde_json::json!(number(value)?)),
            CapabilityKind::MediaPosition => ("set_position", serde_json::json!(number(value)?)),
            CapabilityKind::MediaSource => {
                let requested = text(value)?;
                let app = self
                    .snapshots
                    .read()
                    .await
                    .get(identifier)
                    .and_then(|state| {
                        state.apps.iter().find(|app| {
                            app.name.eq_ignore_ascii_case(requested) || app.identifier == requested
                        })
                    })
                    .map(|app| app.identifier.clone())
                    .ok_or_else(|| AppleTvError::Request("unknown Apple TV application".into()))?;
                ("launch_app", serde_json::json!(app))
            }
            _ => {
                return Err(AppleTvError::Request(
                    "unsupported Apple TV capability command".into(),
                ));
            }
        };
        let _: serde_json::Value = self
            .request(serde_json::json!({
                "action": "command",
                "identifier": identifier,
                "command": command,
                "value": value,
            }))
            .await?;
        Ok(())
    }
}

fn media_command(value: &str) -> Result<&'static str, AppleTvError> {
    match value.to_ascii_lowercase().as_str() {
        "play" | "playing" => Ok("play"),
        "pause" | "paused" => Ok("pause"),
        "stop" | "stopped" => Ok("stop"),
        "next" => Ok("next"),
        "previous" => Ok("previous"),
        _ => Err(AppleTvError::Request("unsupported media command".into())),
    }
}

fn remote_command(value: &str) -> Result<&str, AppleTvError> {
    const ALLOWED: &[&str] = &[
        "home",
        "home_hold",
        "menu",
        "top_menu",
        "up",
        "down",
        "left",
        "right",
        "select",
        "play_pause",
        "skip_forward",
        "skip_backward",
        "volume_up",
        "volume_down",
        "power_on",
        "power_off",
    ];
    ALLOWED
        .iter()
        .copied()
        .find(|command| command.eq_ignore_ascii_case(value))
        .ok_or_else(|| AppleTvError::Request("unsupported remote command".into()))
}

fn text(value: &CapabilityValue) -> Result<&str, AppleTvError> {
    match value {
        CapabilityValue::Text(value) => Ok(value),
        _ => Err(AppleTvError::Request(
            "Apple TV command requires text".into(),
        )),
    }
}

fn boolean(value: &CapabilityValue) -> Result<bool, AppleTvError> {
    match value {
        CapabilityValue::Boolean(value) => Ok(*value),
        _ => Err(AppleTvError::Request(
            "Apple TV power requires a boolean".into(),
        )),
    }
}

fn number(value: &CapabilityValue) -> Result<f64, AppleTvError> {
    match value {
        CapabilityValue::Number(value) if value.is_finite() => Ok(*value),
        _ => Err(AppleTvError::Request(
            "Apple TV command requires a number".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_media_and_remote_commands() {
        assert_eq!(media_command("playing").expect("play"), "play");
        assert_eq!(remote_command("home_hold").expect("home"), "home_hold");
        assert!(remote_command("factory_reset").is_err());
    }
}

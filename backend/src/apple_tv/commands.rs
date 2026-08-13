use super::{AppleTvError, AppleTvService};
use crate::domain::{CapabilityKind, CapabilityValue};

impl AppleTvService {
    pub async fn command(
        &self,
        identifier: &str,
        kind: &CapabilityKind,
        value: &CapabilityValue,
    ) -> Result<(), AppleTvError> {
        let command = match kind {
            CapabilityKind::Switch => {
                if boolean(value)? {
                    haven_apple_tv::Command::PowerOn
                } else {
                    haven_apple_tv::Command::PowerOff
                }
            }
            CapabilityKind::MediaState => media_command(text(value)?)?,
            CapabilityKind::RemoteCommand => remote_command(text(value)?)?,
            CapabilityKind::MediaVolume => haven_apple_tv::Command::SetVolume(number(value)?),
            CapabilityKind::MediaSource => {
                haven_apple_tv::Command::LaunchApp(text(value)?.to_owned())
            }
            _ => {
                return Err(AppleTvError::Request(
                    "unsupported Apple TV capability command".into(),
                ));
            }
        };
        self.send_command(identifier.to_owned(), command).await
    }
}

fn media_command(value: &str) -> Result<haven_apple_tv::Command, AppleTvError> {
    match value.to_ascii_lowercase().as_str() {
        "play" | "playing" => Ok(haven_apple_tv::Command::Play),
        "pause" | "paused" | "stop" | "stopped" => Ok(haven_apple_tv::Command::Pause),
        "next" => Ok(haven_apple_tv::Command::Next),
        "previous" => Ok(haven_apple_tv::Command::Previous),
        _ => Err(AppleTvError::Request("unsupported media command".into())),
    }
}

fn remote_command(value: &str) -> Result<haven_apple_tv::Command, AppleTvError> {
    match value.to_ascii_lowercase().as_str() {
        "home" => Ok(haven_apple_tv::Command::Home),
        "home_hold" => Ok(haven_apple_tv::Command::HomeHold),
        "menu" => Ok(haven_apple_tv::Command::Menu),
        "top_menu" => Ok(haven_apple_tv::Command::TopMenu),
        "up" => Ok(haven_apple_tv::Command::Up),
        "down" => Ok(haven_apple_tv::Command::Down),
        "left" => Ok(haven_apple_tv::Command::Left),
        "right" => Ok(haven_apple_tv::Command::Right),
        "select" => Ok(haven_apple_tv::Command::Select),
        "play_pause" => Ok(haven_apple_tv::Command::PlayPause),
        "skip_forward" => Ok(haven_apple_tv::Command::SkipForward),
        "skip_backward" => Ok(haven_apple_tv::Command::SkipBackward),
        "volume_up" => Ok(haven_apple_tv::Command::VolumeUp),
        "volume_down" => Ok(haven_apple_tv::Command::VolumeDown),
        "power_on" => Ok(haven_apple_tv::Command::PowerOn),
        "power_off" => Ok(haven_apple_tv::Command::PowerOff),
        _ => Err(AppleTvError::Request("unsupported remote command".into())),
    }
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
        assert_eq!(
            media_command("playing").expect("play"),
            haven_apple_tv::Command::Play
        );
        assert_eq!(
            remote_command("home_hold").expect("home"),
            haven_apple_tv::Command::HomeHold
        );
        assert!(remote_command("factory_reset").is_err());
    }
}

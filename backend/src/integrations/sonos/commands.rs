use super::canonical_uid;
use crate::integrations::upnp;
use anyhow::{Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SonosPlayMode {
    Normal,
    RepeatAll,
    RepeatOne,
    Shuffle,
    ShuffleNoRepeat,
    ShuffleRepeatOne,
}

impl SonosPlayMode {
    fn wire(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::RepeatAll => "REPEAT_ALL",
            Self::RepeatOne => "REPEAT_ONE",
            Self::Shuffle => "SHUFFLE",
            Self::ShuffleNoRepeat => "SHUFFLE_NOREPEAT",
            Self::ShuffleRepeatOne => "SHUFFLE_REPEAT_ONE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SonosCommand {
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek { position_seconds: u64 },
    SetVolume { volume: u8 },
    SetMute { muted: bool },
    SetPlayMode { mode: SonosPlayMode },
    Join { coordinator_uid: String },
    Unjoin,
    ClearQueue,
}

struct ActionSpec {
    service: &'static str,
    action: &'static str,
    arguments: Vec<(String, String)>,
}

pub async fn execute(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
    command: &SonosCommand,
) -> Result<()> {
    let spec = action_spec(command)?;
    let service = device
        .service(spec.service)
        .with_context(|| format!("Sonos player has no {} service", spec.service))?;
    let arguments = spec
        .arguments
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect::<Vec<_>>();
    upnp::soap_action(client, service, spec.action, &arguments).await?;
    Ok(())
}

fn action_spec(command: &SonosCommand) -> Result<ActionSpec> {
    let transport = |action, arguments: Vec<(&str, String)>| ActionSpec {
        service: "AVTransport",
        action,
        arguments: std::iter::once(("InstanceID".into(), "0".into()))
            .chain(
                arguments
                    .into_iter()
                    .map(|(name, value)| (name.into(), value)),
            )
            .collect(),
    };
    Ok(match command {
        SonosCommand::Play => transport("Play", vec![("Speed", "1".into())]),
        SonosCommand::Pause => transport("Pause", vec![]),
        SonosCommand::Stop => transport("Stop", vec![]),
        SonosCommand::Next => transport("Next", vec![]),
        SonosCommand::Previous => transport("Previous", vec![]),
        SonosCommand::Seek { position_seconds } => {
            anyhow::ensure!(
                *position_seconds <= 7 * 24 * 60 * 60,
                "Sonos seek is too large"
            );
            transport(
                "Seek",
                vec![
                    ("Unit", "REL_TIME".into()),
                    ("Target", duration(*position_seconds)),
                ],
            )
        }
        SonosCommand::SetVolume { volume } => {
            anyhow::ensure!(*volume <= 100, "Sonos volume must be between 0 and 100");
            ActionSpec {
                service: "RenderingControl",
                action: "SetVolume",
                arguments: vec![
                    ("InstanceID".into(), "0".into()),
                    ("Channel".into(), "Master".into()),
                    ("DesiredVolume".into(), volume.to_string()),
                ],
            }
        }
        SonosCommand::SetMute { muted } => ActionSpec {
            service: "RenderingControl",
            action: "SetMute",
            arguments: vec![
                ("InstanceID".into(), "0".into()),
                ("Channel".into(), "Master".into()),
                ("DesiredMute".into(), u8::from(*muted).to_string()),
            ],
        },
        SonosCommand::SetPlayMode { mode } => {
            transport("SetPlayMode", vec![("NewPlayMode", mode.wire().into())])
        }
        SonosCommand::Join { coordinator_uid } => {
            let coordinator =
                canonical_uid(coordinator_uid).context("invalid Sonos coordinator identity")?;
            transport(
                "SetAVTransportURI",
                vec![
                    ("CurrentURI", format!("x-rincon:{coordinator}")),
                    ("CurrentURIMetaData", String::new()),
                ],
            )
        }
        SonosCommand::Unjoin => transport("BecomeCoordinatorOfStandaloneGroup", vec![]),
        SonosCommand::ClearQueue => transport("RemoveAllTracksFromQueue", vec![]),
    })
}

fn duration(seconds: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authors_coordinator_join_seek_and_rendering_commands() {
        let join = action_spec(&SonosCommand::Join {
            coordinator_uid: "uuid:rincon_abc01400".into(),
        })
        .expect("join");
        assert_eq!(join.action, "SetAVTransportURI");
        assert_eq!(join.arguments[1].1, "x-rincon:RINCON_ABC01400");

        let seek = action_spec(&SonosCommand::Seek {
            position_seconds: 3_723,
        })
        .expect("seek");
        assert_eq!(seek.arguments[2].1, "01:02:03");

        let volume = action_spec(&SonosCommand::SetVolume { volume: 42 }).expect("volume");
        assert_eq!(volume.service, "RenderingControl");
        assert_eq!(volume.arguments[2].1, "42");
    }

    #[test]
    fn rejects_unsafe_group_identity_and_unbounded_values() {
        assert!(
            action_spec(&SonosCommand::Join {
                coordinator_uid: "RINCON/bad".into()
            })
            .is_err()
        );
        assert!(action_spec(&SonosCommand::SetVolume { volume: 101 }).is_err());
        assert!(
            action_spec(&SonosCommand::Seek {
                position_seconds: 8 * 24 * 60 * 60
            })
            .is_err()
        );
    }
}

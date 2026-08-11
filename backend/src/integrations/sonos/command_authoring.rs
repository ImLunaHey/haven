use super::{SonosCommand, canonical_uid};
use anyhow::{Context, Result};

pub(super) struct ActionSpec {
    pub(super) service: &'static str,
    pub(super) action: &'static str,
    pub(super) arguments: Vec<(String, String)>,
}

pub(super) fn action_spec(command: &SonosCommand) -> Result<ActionSpec> {
    match command {
        SonosCommand::Play => Ok(transport("Play", vec![("Speed", "1".into())])),
        SonosCommand::Pause => Ok(transport("Pause", vec![])),
        SonosCommand::Stop => Ok(transport("Stop", vec![])),
        SonosCommand::Next => Ok(transport("Next", vec![])),
        SonosCommand::Previous => Ok(transport("Previous", vec![])),
        SonosCommand::Seek { position_seconds } => seek(*position_seconds),
        SonosCommand::SeekTrack { index } => seek_track(*index),
        SonosCommand::SetVolume { volume } => volume_spec(*volume),
        SonosCommand::SetMute { muted } => {
            Ok(rendering("SetMute", ("DesiredMute", bool_wire(*muted))))
        }
        SonosCommand::SetCrossfade { enabled } => Ok(transport(
            "SetCrossfadeMode",
            vec![("CrossfadeMode", bool_wire(*enabled))],
        )),
        SonosCommand::SetBass { level } => tone("SetBass", "DesiredBass", *level),
        SonosCommand::SetTreble { level } => tone("SetTreble", "DesiredTreble", *level),
        SonosCommand::SetLoudness { enabled } => Ok(rendering(
            "SetLoudness",
            ("DesiredLoudness", bool_wire(*enabled)),
        )),
        SonosCommand::SetNightSound { enabled } => Ok(rendering(
            "SetNightMode",
            ("DesiredNightMode", bool_wire(*enabled)),
        )),
        SonosCommand::SetSpeechEnhancement { enabled } => Ok(rendering(
            "SetDialogLevel",
            ("DesiredDialogLevel", bool_wire(*enabled)),
        )),
        SonosCommand::SetPlayMode { mode } => Ok(transport(
            "SetPlayMode",
            vec![("NewPlayMode", mode.wire().into())],
        )),
        SonosCommand::SetUri { uri, metadata } => set_uri(uri, metadata),
        SonosCommand::AddUriToQueue {
            uri,
            metadata,
            position,
            as_next,
        } => add_to_queue(uri, metadata, *position, *as_next),
        SonosCommand::RemoveQueueItem { index } => remove_from_queue(*index),
        SonosCommand::Join { coordinator_uid } => join(coordinator_uid),
        SonosCommand::Unjoin => Ok(transport("BecomeCoordinatorOfStandaloneGroup", vec![])),
        SonosCommand::ClearQueue => Ok(transport("RemoveAllTracksFromQueue", vec![])),
    }
}

fn transport(action: &'static str, arguments: Vec<(&str, String)>) -> ActionSpec {
    ActionSpec {
        service: "AVTransport",
        action,
        arguments: std::iter::once(("InstanceID".into(), "0".into()))
            .chain(
                arguments
                    .into_iter()
                    .map(|(name, value)| (name.into(), value)),
            )
            .collect(),
    }
}

fn rendering(action: &'static str, argument: (&str, String)) -> ActionSpec {
    ActionSpec {
        service: "RenderingControl",
        action,
        arguments: vec![
            ("InstanceID".into(), "0".into()),
            ("Channel".into(), "Master".into()),
            (argument.0.into(), argument.1),
        ],
    }
}

fn seek(position_seconds: u64) -> Result<ActionSpec> {
    anyhow::ensure!(
        position_seconds <= 7 * 24 * 60 * 60,
        "Sonos seek is too large"
    );
    Ok(transport(
        "Seek",
        vec![
            ("Unit", "REL_TIME".into()),
            ("Target", duration(position_seconds)),
        ],
    ))
}

fn seek_track(index: u32) -> Result<ActionSpec> {
    bounded_index(index)?;
    Ok(transport(
        "Seek",
        vec![
            ("Unit", "TRACK_NR".into()),
            ("Target", (index + 1).to_string()),
        ],
    ))
}

fn volume_spec(value: u8) -> Result<ActionSpec> {
    anyhow::ensure!(value <= 100, "Sonos volume must be between 0 and 100");
    Ok(rendering("SetVolume", ("DesiredVolume", value.to_string())))
}

fn tone(action: &'static str, field: &str, value: i8) -> Result<ActionSpec> {
    anyhow::ensure!(
        (-10..=10).contains(&value),
        "Sonos tone level is out of range"
    );
    Ok(rendering(action, (field, value.to_string())))
}

fn set_uri(uri: &str, metadata: &str) -> Result<ActionSpec> {
    ensure_uri(uri, metadata)?;
    Ok(transport(
        "SetAVTransportURI",
        vec![
            ("CurrentURI", uri.into()),
            ("CurrentURIMetaData", metadata.into()),
        ],
    ))
}

fn add_to_queue(uri: &str, metadata: &str, position: u32, as_next: bool) -> Result<ActionSpec> {
    ensure_uri(uri, metadata)?;
    bounded_index(position)?;
    Ok(transport(
        "AddURIToQueue",
        vec![
            ("EnqueuedURI", uri.into()),
            ("EnqueuedURIMetaData", metadata.into()),
            ("DesiredFirstTrackNumberEnqueued", position.to_string()),
            ("EnqueueAsNext", bool_wire(as_next)),
        ],
    ))
}

fn remove_from_queue(index: u32) -> Result<ActionSpec> {
    bounded_index(index)?;
    Ok(transport(
        "RemoveTrackFromQueue",
        vec![
            ("ObjectID", format!("Q:0/{}", index + 1)),
            ("UpdateID", "0".into()),
        ],
    ))
}

fn join(coordinator_uid: &str) -> Result<ActionSpec> {
    let coordinator =
        canonical_uid(coordinator_uid).context("invalid Sonos coordinator identity")?;
    Ok(transport(
        "SetAVTransportURI",
        vec![
            ("CurrentURI", format!("x-rincon:{coordinator}")),
            ("CurrentURIMetaData", String::new()),
        ],
    ))
}

fn bounded_index(index: u32) -> Result<()> {
    anyhow::ensure!(index < 100_000, "Sonos queue index is too large");
    Ok(())
}

fn bool_wire(value: bool) -> String {
    u8::from(value).to_string()
}

fn ensure_uri(uri: &str, metadata: &str) -> Result<()> {
    anyhow::ensure!(
        !uri.is_empty() && uri.len() <= 4_096 && metadata.len() <= 64 * 1024,
        "Sonos media URI or metadata is unbounded"
    );
    anyhow::ensure!(
        !uri.chars().any(char::is_control) && !metadata.contains("<!DOCTYPE"),
        "Sonos media URI or metadata is unsafe"
    );
    let scheme = reqwest::Url::parse(uri)
        .ok()
        .map(|url| url.scheme().to_owned())
        .unwrap_or_default();
    anyhow::ensure!(
        matches!(
            scheme.as_str(),
            "http"
                | "https"
                | "x-rincon"
                | "x-rincon-queue"
                | "x-rincon-cpcontainer"
                | "x-rincon-playlist"
                | "x-sonosapi-stream"
                | "x-sonosapi-radio"
                | "x-file-cifs"
        ),
        "unsupported Sonos media URI scheme"
    );
    Ok(())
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
    fn rejects_unsafe_identity_and_unbounded_values() {
        assert!(
            action_spec(&SonosCommand::Join {
                coordinator_uid: "RINCON/bad".into()
            })
            .is_err()
        );
        assert!(action_spec(&SonosCommand::SetVolume { volume: 101 }).is_err());
        assert!(action_spec(&SonosCommand::SetBass { level: 11 }).is_err());
        assert!(
            action_spec(&SonosCommand::SetUri {
                uri: "file:///etc/passwd".into(),
                metadata: String::new(),
            })
            .is_err()
        );
    }

    #[test]
    fn authors_tone_group_and_queue_commands() {
        let bass = action_spec(&SonosCommand::SetBass { level: -3 }).expect("bass");
        assert_eq!(bass.action, "SetBass");
        let crossfade =
            action_spec(&SonosCommand::SetCrossfade { enabled: true }).expect("crossfade");
        assert_eq!(crossfade.arguments[1].1, "1");
        let enqueue = action_spec(&SonosCommand::AddUriToQueue {
            uri: "x-rincon-playlist:RINCON_ABC#1".into(),
            metadata: "<DIDL-Lite/>".into(),
            position: 0,
            as_next: false,
        })
        .expect("queue");
        assert_eq!(enqueue.action, "AddURIToQueue");
        let remove = action_spec(&SonosCommand::RemoveQueueItem { index: 2 }).expect("remove");
        assert_eq!(remove.arguments[1].1, "Q:0/3");
    }
}

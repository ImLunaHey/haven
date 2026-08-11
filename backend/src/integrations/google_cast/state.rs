use super::CastSnapshot;
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) fn observations(snapshot: &CastSnapshot) -> Vec<ObservedCapability> {
    let mut values = vec![
        observed(
            "Available",
            CapabilityKind::Connectivity,
            CapabilityValue::Boolean(true),
            None,
            false,
            Vec::new(),
        ),
        observed(
            "Playback",
            CapabilityKind::MediaState,
            CapabilityValue::Text(snapshot.playback.clone()),
            None,
            true,
            vec!["play".into(), "pause".into(), "stop".into()],
        ),
        observed(
            "Volume",
            CapabilityKind::MediaVolume,
            CapabilityValue::Number(snapshot.volume_percent),
            Some("%"),
            true,
            Vec::new(),
        ),
        observed(
            "Muted",
            CapabilityKind::MediaMuted,
            CapabilityValue::Boolean(snapshot.muted),
            None,
            true,
            Vec::new(),
        ),
        observed(
            "Media source",
            CapabilityKind::MediaSource,
            CapabilityValue::Text(snapshot.source.clone().unwrap_or_default()),
            None,
            true,
            Vec::new(),
        ),
    ];
    if let Some(position) = snapshot.position_seconds {
        values.push(observed(
            "Position",
            CapabilityKind::MediaPosition,
            CapabilityValue::Number(position),
            Some("s"),
            false,
            Vec::new(),
        ));
    }
    if let Some(duration) = snapshot.duration_seconds {
        values.push(observed(
            "Duration",
            CapabilityKind::Duration,
            CapabilityValue::Number(duration),
            Some("s"),
            false,
            Vec::new(),
        ));
    }
    if let Some(label) = snapshot
        .now_playing
        .as_ref()
        .or(snapshot.application.as_ref())
    {
        values.push(observed(
            "Now playing",
            CapabilityKind::Text,
            CapabilityValue::Text(label.clone()),
            None,
            false,
            Vec::new(),
        ));
    }
    values
}

fn observed(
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
    fn exposes_typed_media_state_and_only_supported_transport_actions() {
        let snapshot = CastSnapshot {
            playback: "pause".into(),
            volume_percent: 42.0,
            muted: false,
            source: Some("https://home.test/movie.mp4".into()),
            position_seconds: Some(12.0),
            duration_seconds: Some(120.0),
            application: Some("Default Media Receiver".into()),
            now_playing: Some("Movie night".into()),
        };
        let values = observations(&snapshot);
        let playback = values
            .iter()
            .find(|value| value.kind == CapabilityKind::MediaState)
            .expect("playback");
        assert_eq!(playback.options, ["play", "pause", "stop"]);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Duration)
        );
    }
}

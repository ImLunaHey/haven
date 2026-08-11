use super::{Service, observation, push_number, soap};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) async fn observe_transport(
    client: &reqwest::Client,
    service: &Service,
    output: &mut Vec<ObservedCapability>,
) {
    if let Ok(values) =
        soap::action(client, service, "GetTransportInfo", &[("InstanceID", "0")]).await
        && let Some(state) = values.get("CurrentTransportState")
    {
        output.push(ObservedCapability {
            name: Some("Playback".into()),
            kind: CapabilityKind::MediaState,
            value: CapabilityValue::Text(playback_state(state).into()),
            unit: None,
            writable: true,
            options: vec![
                "play".into(),
                "pause".into(),
                "stop".into(),
                "previous".into(),
                "next".into(),
            ],
        });
    }
    if let Ok(values) =
        soap::action(client, service, "GetPositionInfo", &[("InstanceID", "0")]).await
    {
        if let Some(position) = values
            .get("RelTime")
            .and_then(|value| duration_seconds(value))
        {
            output.push(observation(
                "Position",
                CapabilityKind::MediaPosition,
                CapabilityValue::Number(position),
                Some("s"),
            ));
        }
        if let Some(duration) = values
            .get("TrackDuration")
            .and_then(|value| duration_seconds(value))
        {
            output.push(observation(
                "Duration",
                CapabilityKind::Duration,
                CapabilityValue::Number(duration),
                Some("s"),
            ));
        }
        output.push(ObservedCapability {
            name: Some("Media source".into()),
            kind: CapabilityKind::MediaSource,
            value: CapabilityValue::Text(values.get("TrackURI").cloned().unwrap_or_default()),
            unit: None,
            writable: true,
            options: Vec::new(),
        });
    }
}

pub(super) async fn observe_rendering(
    client: &reqwest::Client,
    service: &Service,
    output: &mut Vec<ObservedCapability>,
) {
    let arguments = [("InstanceID", "0"), ("Channel", "Master")];
    if let Ok(values) = soap::action(client, service, "GetVolume", &arguments).await {
        push_number(
            output,
            &values,
            "CurrentVolume",
            "Volume",
            CapabilityKind::MediaVolume,
            "%",
        );
        if let Some(volume) = output
            .last_mut()
            .filter(|item| item.kind == CapabilityKind::MediaVolume)
        {
            volume.writable = true;
        }
    }
    if let Ok(values) = soap::action(client, service, "GetMute", &arguments).await
        && let Some(muted) = values
            .get("CurrentMute")
            .and_then(|value| parse_boolean(value))
    {
        output.push(ObservedCapability {
            name: Some("Muted".into()),
            kind: CapabilityKind::MediaMuted,
            value: CapabilityValue::Boolean(muted),
            unit: None,
            writable: true,
            options: Vec::new(),
        });
    }
}

fn playback_state(value: &str) -> &'static str {
    match value.to_ascii_uppercase().as_str() {
        "PLAYING" | "TRANSITIONING" => "play",
        "PAUSED_PLAYBACK" | "PAUSED_RECORDING" => "pause",
        _ => "stop",
    }
}

fn duration_seconds(value: &str) -> Option<f64> {
    let mut parts = value.split(':');
    let hours = parts.next()?.parse::<f64>().ok()?;
    let minutes = parts.next()?.parse::<f64>().ok()?;
    let seconds = parts.next()?.parse::<f64>().ok()?;
    (parts.next().is_none() && hours.is_finite() && minutes.is_finite() && seconds.is_finite())
        .then_some(hours * 3600.0 + minutes * 60.0 + seconds)
}

fn parse_boolean(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" => Some(true),
        "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dlna_time_transport_and_boolean_values() {
        assert_eq!(duration_seconds("01:02:03.500"), Some(3723.5));
        assert_eq!(playback_state("PAUSED_PLAYBACK"), "pause");
        assert_eq!(playback_state("NO_MEDIA_PRESENT"), "stop");
        assert_eq!(parse_boolean("yes"), Some(true));
        assert_eq!(parse_boolean("off"), None);
    }
}

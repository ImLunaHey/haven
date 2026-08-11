use super::{Service, UpnpDevice, observation, push_number, soap};
use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::Result;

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

pub(super) async fn command(
    client: &reqwest::Client,
    device: &UpnpDevice,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    match kind {
        CapabilityKind::MediaState => command_transport(client, device, text(value)?).await,
        CapabilityKind::MediaVolume => {
            let volume = number(value)?.round().clamp(0.0, 100.0).to_string();
            command_rendering(
                client,
                device,
                "SetVolume",
                &[("DesiredVolume", volume.as_str())],
            )
            .await
        }
        CapabilityKind::MediaMuted => {
            let muted = if boolean(value)? { "1" } else { "0" };
            command_rendering(client, device, "SetMute", &[("DesiredMute", muted)]).await
        }
        CapabilityKind::MediaSource => {
            let uri = text(value)?;
            anyhow::ensure!(
                uri.len() <= 2048
                    && reqwest::Url::parse(uri)
                        .is_ok_and(|url| matches!(url.scheme(), "http" | "https")),
                "media source must be a bounded HTTP(S) URL"
            );
            command_av(
                client,
                device,
                "SetAVTransportURI",
                &[("CurrentURI", uri), ("CurrentURIMetaData", "")],
            )
            .await
        }
        _ => anyhow::bail!("unsupported UPnP capability command"),
    }
}

async fn command_transport(
    client: &reqwest::Client,
    device: &UpnpDevice,
    command: &str,
) -> Result<()> {
    match command {
        "play" | "playing" | "resume" => {
            command_av(client, device, "Play", &[("Speed", "1")]).await
        }
        "pause" | "paused" => command_av(client, device, "Pause", &[]).await,
        "stop" | "stopped" | "idle" => command_av(client, device, "Stop", &[]).await,
        "next" => command_av(client, device, "Next", &[]).await,
        "previous" => command_av(client, device, "Previous", &[]).await,
        _ => anyhow::bail!("unsupported media transport command"),
    }
}

async fn command_av(
    client: &reqwest::Client,
    device: &UpnpDevice,
    action: &str,
    arguments: &[(&str, &str)],
) -> Result<()> {
    let service = device
        .av_transport_service()
        .ok_or_else(|| anyhow::anyhow!("renderer has no AVTransport service"))?;
    let mut all = vec![("InstanceID", "0")];
    all.extend_from_slice(arguments);
    soap::action(client, service, action, &all)
        .await
        .map(|_| ())
}

async fn command_rendering(
    client: &reqwest::Client,
    device: &UpnpDevice,
    action: &str,
    arguments: &[(&str, &str)],
) -> Result<()> {
    let service = device
        .rendering_control_service()
        .ok_or_else(|| anyhow::anyhow!("renderer has no RenderingControl service"))?;
    let mut all = vec![("InstanceID", "0"), ("Channel", "Master")];
    all.extend_from_slice(arguments);
    soap::action(client, service, action, &all)
        .await
        .map(|_| ())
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

fn text(value: &CapabilityValue) -> Result<&str> {
    match value {
        CapabilityValue::Text(value) => Ok(value),
        _ => anyhow::bail!("expected text value"),
    }
}
fn number(value: &CapabilityValue) -> Result<f64> {
    value
        .number()
        .filter(|value| value.is_finite())
        .ok_or_else(|| anyhow::anyhow!("expected finite number"))
}
fn boolean(value: &CapabilityValue) -> Result<bool> {
    value
        .boolean()
        .ok_or_else(|| anyhow::anyhow!("expected boolean value"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    #[test]
    fn parses_dlna_time_and_transport_state() {
        assert_eq!(duration_seconds("01:02:03.500"), Some(3723.5));
        assert_eq!(playback_state("PAUSED_PLAYBACK"), "pause");
        assert_eq!(playback_state("NO_MEDIA_PRESENT"), "stop");
    }

    #[tokio::test]
    async fn sends_standard_play_action_to_renderer() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let control_url =
            reqwest::Url::parse(&format!("http://{address}/avtransport")).expect("url");
        let device = UpnpDevice {
            udn: "uuid:renderer".into(),
            name: "Renderer".into(),
            manufacturer: None,
            model: None,
            location: control_url.clone(),
            device_type: "urn:schemas-upnp-org:device:MediaRenderer:2".into(),
            services: vec![Service {
                service_type: "urn:schemas-upnp-org:service:AVTransport:2".into(),
                control_url,
                event_sub_url: None,
            }],
        };
        let exchange = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = Vec::new();
            let mut buffer = [0_u8; 2048];
            while !request
                .windows(b"</s:Envelope>".len())
                .any(|window| window == b"</s:Envelope>")
            {
                let length = stream.read(&mut buffer).await.expect("read");
                if length == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..length]);
            }
            let body = b"<s:Envelope xmlns:s=\"urn:soap\"><s:Body><u:PlayResponse xmlns:u=\"urn:service\" /></s:Body></s:Envelope>";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream
                .write_all(response.as_bytes())
                .await
                .expect("headers");
            stream.write_all(body).await.expect("body");
            String::from_utf8(request).expect("request")
        });
        command(
            &reqwest::Client::new(),
            &device,
            &CapabilityKind::MediaState,
            &CapabilityValue::Text("play".into()),
        )
        .await
        .expect("command");
        let request = exchange.await.expect("exchange");
        assert!(
            request
                .to_ascii_lowercase()
                .contains("soapaction: \"urn:schemas-upnp-org:service:avtransport:2#play\"")
        );
        assert!(request.contains("<Speed>1</Speed>"));
    }
}

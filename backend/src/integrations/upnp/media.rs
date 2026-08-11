use super::{UpnpDevice, connection, didl, soap};
use crate::{
    DlnaObject, DlnaPlaybackSelection,
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::Result;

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

pub(super) async fn play_object(
    client: &reqwest::Client,
    renderer: &UpnpDevice,
    object: DlnaObject,
) -> Result<DlnaPlaybackSelection> {
    let selected = connection::select_resource(client, renderer, &object.resources).await?;
    let metadata = didl::metadata(&object, &selected.resource, &selected.protocol_info)?;
    command_av(
        client,
        renderer,
        "SetAVTransportURI",
        &[
            ("CurrentURI", selected.resource.url.as_str()),
            ("CurrentURIMetaData", metadata.as_str()),
        ],
    )
    .await?;
    command_av(client, renderer, "Play", &[("Speed", "1")]).await?;
    Ok(DlnaPlaybackSelection {
        title: object.title,
        resource: selected.resource,
        protocol_info: selected.protocol_info,
    })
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
    use crate::integrations::upnp::Service;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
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

    #[tokio::test]
    async fn sends_selected_resource_with_escaped_didl_metadata_before_playing() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let control_url =
            reqwest::Url::parse(&format!("http://{address}/avtransport")).expect("control URL");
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
            let mut requests = Vec::new();
            for action in ["SetAVTransportURI", "Play"] {
                let (mut stream, _) = listener.accept().await.expect("accept");
                let mut request = Vec::new();
                let mut buffer = [0_u8; 4096];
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
                let body = format!(
                    "<s:Envelope xmlns:s=\"urn:soap\"><s:Body><u:{action}Response xmlns:u=\"urn:service\" /></s:Body></s:Envelope>"
                );
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream
                    .write_all(response.as_bytes())
                    .await
                    .expect("response");
                requests.push(String::from_utf8(request).expect("request"));
            }
            requests
        });
        let object = crate::DlnaObject {
            id: "track&1".into(),
            parent_id: "music".into(),
            title: "Night <Drive>".into(),
            kind: crate::DlnaObjectKind::Audio,
            child_count: None,
            album_art_url: None,
            creator: None,
            artist: Some("Luna".into()),
            album: None,
            resources: vec![crate::DlnaResource {
                url: "http://10.0.0.20/track.flac".into(),
                protocol_info: Some("http-get:*:audio/flac:*".into()),
                mime_type: Some("audio/flac".into()),
                duration_seconds: Some(222.5),
                size_bytes: Some(1234),
            }],
        };
        let selected = play_object(&reqwest::Client::new(), &device, object)
            .await
            .expect("play object");
        assert_eq!(selected.title, "Night <Drive>");
        let requests = exchange.await.expect("exchange");
        assert!(requests[0].contains("SetAVTransportURI"));
        assert!(requests[0].contains("Night &amp;lt;Drive&amp;gt;"));
        assert!(requests[0].contains("http://10.0.0.20/track.flac"));
        assert!(requests[1].contains("<Speed>1</Speed>"));
    }
}

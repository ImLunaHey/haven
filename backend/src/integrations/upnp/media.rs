use super::{DlnaConnection, UpnpDevice, connection, connection_lifecycle, didl, soap};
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
    connection: Option<&DlnaConnection>,
) -> Result<()> {
    match kind {
        CapabilityKind::MediaState => {
            command_transport(client, device, text(value)?, transport_id(connection)).await
        }
        CapabilityKind::MediaVolume => {
            let volume = number(value)?.round().clamp(0.0, 100.0).to_string();
            command_rendering(
                client,
                device,
                rendering_id(connection),
                "SetVolume",
                &[("DesiredVolume", volume.as_str())],
            )
            .await
        }
        CapabilityKind::MediaMuted => {
            let muted = if boolean(value)? { "1" } else { "0" };
            command_rendering(
                client,
                device,
                rendering_id(connection),
                "SetMute",
                &[("DesiredMute", muted)],
            )
            .await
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
                transport_id(connection),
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
    previous: Option<DlnaConnection>,
) -> Result<(DlnaPlaybackSelection, Option<DlnaConnection>)> {
    let selected = connection::select_resource(client, renderer, &object.resources).await?;
    let metadata = didl::metadata(&object, &selected.resource, &selected.protocol_info)?;
    if let Some(previous) = previous
        && let Err(error) = connection_lifecycle::complete(client, renderer, previous).await
    {
        tracing::debug!(%error, renderer = %renderer.name, "stale DLNA connection cleanup failed");
    }
    let connection =
        connection_lifecycle::prepare(client, renderer, &selected.protocol_info).await?;
    let playback = async {
        command_av(
            client,
            renderer,
            transport_id(connection.as_ref()),
            "SetAVTransportURI",
            &[
                ("CurrentURI", selected.resource.url.as_str()),
                ("CurrentURIMetaData", metadata.as_str()),
            ],
        )
        .await?;
        command_av(
            client,
            renderer,
            transport_id(connection.as_ref()),
            "Play",
            &[("Speed", "1")],
        )
        .await
    }
    .await;
    if let Err(error) = playback {
        if let Some(connection) = connection {
            let _ = connection_lifecycle::complete(client, renderer, connection).await;
        }
        return Err(error);
    }
    Ok((
        DlnaPlaybackSelection {
            title: object.title,
            resource: selected.resource,
            protocol_info: selected.protocol_info,
        },
        connection,
    ))
}

async fn command_transport(
    client: &reqwest::Client,
    device: &UpnpDevice,
    command: &str,
    instance_id: u32,
) -> Result<()> {
    match command {
        "play" | "playing" | "resume" => {
            command_av(client, device, instance_id, "Play", &[("Speed", "1")]).await
        }
        "pause" | "paused" => command_av(client, device, instance_id, "Pause", &[]).await,
        "stop" | "stopped" | "idle" => command_av(client, device, instance_id, "Stop", &[]).await,
        "next" => command_av(client, device, instance_id, "Next", &[]).await,
        "previous" => command_av(client, device, instance_id, "Previous", &[]).await,
        _ => anyhow::bail!("unsupported media transport command"),
    }
}

async fn command_av(
    client: &reqwest::Client,
    device: &UpnpDevice,
    instance_id: u32,
    action: &str,
    arguments: &[(&str, &str)],
) -> Result<()> {
    let service = device
        .av_transport_service()
        .ok_or_else(|| anyhow::anyhow!("renderer has no AVTransport service"))?;
    let instance_id = instance_id.to_string();
    let mut all = vec![("InstanceID", instance_id.as_str())];
    all.extend_from_slice(arguments);
    soap::action(client, service, action, &all)
        .await
        .map(|_| ())
}

async fn command_rendering(
    client: &reqwest::Client,
    device: &UpnpDevice,
    instance_id: u32,
    action: &str,
    arguments: &[(&str, &str)],
) -> Result<()> {
    let service = device
        .rendering_control_service()
        .ok_or_else(|| anyhow::anyhow!("renderer has no RenderingControl service"))?;
    let instance_id = instance_id.to_string();
    let mut all = vec![("InstanceID", instance_id.as_str()), ("Channel", "Master")];
    all.extend_from_slice(arguments);
    soap::action(client, service, action, &all)
        .await
        .map(|_| ())
}

fn transport_id(connection: Option<&DlnaConnection>) -> u32 {
    connection.map_or(0, |connection| connection.av_transport_id)
}

fn rendering_id(connection: Option<&DlnaConnection>) -> u32 {
    connection.map_or(0, |connection| connection.rendering_control_id)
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

    fn renderer(control_url: reqwest::Url) -> UpnpDevice {
        UpnpDevice {
            udn: "uuid:renderer".into(),
            name: "Renderer".into(),
            manufacturer: None,
            model: None,
            location: control_url.clone(),
            device_type: "urn:schemas-upnp-org:device:MediaRenderer:2".into(),
            services: vec![Service {
                service_type: "urn:schemas-upnp-org:service:AVTransport:2".into(),
                scpd_url: None,
                control_url,
                event_sub_url: None,
            }],
        }
    }

    fn audio_object() -> crate::DlnaObject {
        crate::DlnaObject {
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
        }
    }

    #[tokio::test]
    async fn sends_standard_play_action_to_renderer() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let control_url =
            reqwest::Url::parse(&format!("http://{address}/avtransport")).expect("url");
        let device = renderer(control_url);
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
        let connection = DlnaConnection {
            connection_id: 7,
            av_transport_id: 2,
            rendering_control_id: 3,
        };
        command(
            &reqwest::Client::new(),
            &device,
            &CapabilityKind::MediaState,
            &CapabilityValue::Text("play".into()),
            Some(&connection),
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
        assert!(request.contains("<InstanceID>2</InstanceID>"));
    }

    #[tokio::test]
    async fn sends_selected_resource_with_escaped_didl_metadata_before_playing() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let control_url =
            reqwest::Url::parse(&format!("http://{address}/avtransport")).expect("control URL");
        let device = renderer(control_url);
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
        let object = audio_object();
        let (selected, connection) = play_object(&reqwest::Client::new(), &device, object, None)
            .await
            .expect("play object");
        assert_eq!(selected.title, "Night <Drive>");
        assert_eq!(connection, None);
        let requests = exchange.await.expect("exchange");
        assert!(requests[0].contains("SetAVTransportURI"));
        assert!(requests[0].contains("Night &amp;lt;Drive&amp;gt;"));
        assert!(requests[0].contains("http://10.0.0.20/track.flac"));
        assert!(requests[1].contains("<Speed>1</Speed>"));
    }
}

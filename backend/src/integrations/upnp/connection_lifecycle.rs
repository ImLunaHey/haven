use super::{UpnpDevice, scpd, soap};
use anyhow::{Context, Result};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DlnaConnection {
    pub(crate) connection_id: u32,
    pub(crate) av_transport_id: u32,
    pub(crate) rendering_control_id: u32,
}

pub(super) async fn prepare(
    client: &reqwest::Client,
    renderer: &UpnpDevice,
    protocol_info: &str,
) -> Result<Option<DlnaConnection>> {
    let Some(service) = renderer.connection_manager_service() else {
        return Ok(None);
    };
    if !scpd::supports_action(client, service, "PrepareForConnection")
        .await
        .unwrap_or(false)
    {
        return Ok(None);
    }
    let values = soap::action(
        client,
        service,
        "PrepareForConnection",
        &[
            ("RemoteProtocolInfo", protocol_info),
            ("PeerConnectionManager", ""),
            ("PeerConnectionID", "-1"),
            ("Direction", "Input"),
        ],
    )
    .await?;
    parse_connection(&values).map(Some)
}

pub(super) async fn complete(
    client: &reqwest::Client,
    renderer: &UpnpDevice,
    connection: DlnaConnection,
) -> Result<()> {
    let service = renderer
        .connection_manager_service()
        .context("renderer has no ConnectionManager service")?;
    let connection_id = connection.connection_id.to_string();
    soap::action(
        client,
        service,
        "ConnectionComplete",
        &[("ConnectionID", connection_id.as_str())],
    )
    .await
    .map(|_| ())
}

fn parse_connection(values: &HashMap<String, String>) -> Result<DlnaConnection> {
    Ok(DlnaConnection {
        connection_id: parse_id(values, "ConnectionID")?,
        av_transport_id: parse_id(values, "AVTransportID")?,
        rendering_control_id: parse_id(values, "RcsID")?,
    })
}

fn parse_id(values: &HashMap<String, String>, field: &str) -> Result<u32> {
    values
        .get(field)
        .with_context(|| format!("PrepareForConnection response has no {field}"))?
        .parse::<u32>()
        .with_context(|| format!("PrepareForConnection returned an invalid {field}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::upnp::Service;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn accepts_only_complete_unsigned_connection_identifiers() {
        let values = HashMap::from([
            ("ConnectionID".into(), "7".into()),
            ("AVTransportID".into(), "2".into()),
            ("RcsID".into(), "3".into()),
        ]);
        assert_eq!(
            parse_connection(&values).expect("connection"),
            DlnaConnection {
                connection_id: 7,
                av_transport_id: 2,
                rendering_control_id: 3,
            }
        );
        let mut invalid = values;
        invalid.insert("RcsID".into(), "-1".into());
        assert!(parse_connection(&invalid).is_err());
    }

    #[tokio::test]
    async fn prepares_and_completes_the_advertised_renderer_connection() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let base = reqwest::Url::parse(&format!("http://{address}/")).expect("base URL");
        let renderer = UpnpDevice {
            udn: "uuid:renderer".into(),
            name: "Renderer".into(),
            manufacturer: None,
            model: None,
            location: base.clone(),
            device_type: "urn:schemas-upnp-org:device:MediaRenderer:2".into(),
            services: vec![Service {
                service_type: "urn:schemas-upnp-org:service:ConnectionManager:2".into(),
                scpd_url: Some(base.join("connection.xml").expect("SCPD URL")),
                control_url: base.join("control").expect("control URL"),
                event_sub_url: None,
            }],
        };
        let exchange = tokio::spawn(async move {
            let bodies = [
                r#"<scpd><actionList><action><name>PrepareForConnection</name></action><action><name>ConnectionComplete</name></action></actionList></scpd>"#,
                r#"<s:Envelope xmlns:s="urn:soap"><s:Body><u:PrepareForConnectionResponse xmlns:u="urn:service"><ConnectionID>7</ConnectionID><AVTransportID>2</AVTransportID><RcsID>3</RcsID></u:PrepareForConnectionResponse></s:Body></s:Envelope>"#,
                r#"<s:Envelope xmlns:s="urn:soap"><s:Body><u:ConnectionCompleteResponse xmlns:u="urn:service" /></s:Body></s:Envelope>"#,
            ];
            let mut requests = Vec::new();
            for body in bodies {
                let (mut stream, _) = listener.accept().await.expect("accept");
                let mut request = vec![0_u8; 8192];
                let length = stream.read(&mut request).await.expect("read");
                request.truncate(length);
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
        let connection = prepare(
            &reqwest::Client::new(),
            &renderer,
            "http-get:*:audio/mpeg:*",
        )
        .await
        .expect("prepare")
        .expect("connection");
        assert_eq!(connection.connection_id, 7);
        complete(&reqwest::Client::new(), &renderer, connection)
            .await
            .expect("complete");
        let requests = exchange.await.expect("exchange");
        assert!(
            requests[1]
                .contains("<RemoteProtocolInfo>http-get:*:audio/mpeg:*</RemoteProtocolInfo>")
        );
        assert!(requests[1].contains("<Direction>Input</Direction>"));
        assert!(requests[2].contains("<ConnectionID>7</ConnectionID>"));
    }
}

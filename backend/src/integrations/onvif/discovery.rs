use anyhow::{Context, Result};
use quick_xml::{Reader, events::Event};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    time::{Duration, Instant},
};
use tokio::net::UdpSocket;
use uuid::Uuid;

const MULTICAST: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(239, 255, 255, 250)), 3702);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredCamera {
    pub endpoint_reference: String,
    pub device_service: reqwest::Url,
    pub scopes: Vec<String>,
}

pub async fn discover(search_seconds: u64) -> Result<Vec<DiscoveredCamera>> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("could not bind ONVIF discovery socket")?;
    socket
        .set_broadcast(true)
        .context("could not configure ONVIF discovery socket")?;
    let probe = probe(Uuid::new_v4());
    socket
        .send_to(probe.as_bytes(), MULTICAST)
        .await
        .context("could not send ONVIF discovery probe")?;
    let deadline = Instant::now() + Duration::from_secs(search_seconds.clamp(1, 10));
    let mut cameras = HashMap::new();
    let mut buffer = vec![0_u8; 65_536];
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        let received = tokio::time::timeout(remaining, socket.recv_from(&mut buffer)).await;
        let Ok(Ok((length, source))) = received else {
            break;
        };
        let Ok(xml) = std::str::from_utf8(&buffer[..length]) else {
            continue;
        };
        if let Ok(camera) = parse_response(xml, source) {
            cameras
                .entry(camera.endpoint_reference.clone())
                .or_insert(camera);
        }
    }
    Ok(cameras.into_values().collect())
}

fn probe(id: Uuid) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><e:Envelope xmlns:e=\"http://www.w3.org/2003/05/soap-envelope\" xmlns:w=\"http://schemas.xmlsoap.org/ws/2004/08/addressing\" xmlns:d=\"http://schemas.xmlsoap.org/ws/2005/04/discovery\" xmlns:dn=\"http://www.onvif.org/ver10/network/wsdl\"><e:Header><w:MessageID>urn:uuid:{id}</w:MessageID><w:To e:mustUnderstand=\"true\">urn:schemas-xmlsoap-org:ws:2005:04:discovery</w:To><w:Action e:mustUnderstand=\"true\">http://schemas.xmlsoap.org/ws/2005/04/discovery/Probe</w:Action></e:Header><e:Body><d:Probe><d:Types>dn:NetworkVideoTransmitter</d:Types></d:Probe></e:Body></e:Envelope>"
    )
}

fn parse_response(xml: &str, source: SocketAddr) -> Result<DiscoveredCamera> {
    anyhow::ensure!(xml.len() <= 65_536, "ONVIF discovery response is too large");
    let fields = text_fields(xml)?;
    let endpoint_reference = fields
        .get("Address")
        .and_then(|values| values.first())
        .filter(|value| !value.is_empty() && value.len() <= 256)
        .cloned()
        .context("ONVIF response has no endpoint reference")?;
    let device_service = fields
        .get("XAddrs")
        .into_iter()
        .flatten()
        .flat_map(|value| value.split_ascii_whitespace())
        .filter_map(|value| reqwest::Url::parse(value).ok())
        .find(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().and_then(|host| host.parse::<IpAddr>().ok()) == Some(source.ip())
        })
        .context("ONVIF service address does not match the responder")?;
    let scopes = fields
        .get("Scopes")
        .into_iter()
        .flatten()
        .flat_map(|value| value.split_ascii_whitespace())
        .filter(|value| value.len() <= 512)
        .take(64)
        .map(str::to_owned)
        .collect();
    Ok(DiscoveredCamera {
        endpoint_reference,
        device_service,
        scopes,
    })
}

fn text_fields(xml: &str) -> Result<HashMap<String, Vec<String>>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut field = None;
    let mut fields = HashMap::<String, Vec<String>>::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                field = Some(String::from_utf8_lossy(start.local_name().as_ref()).into_owned())
            }
            Ok(Event::Text(text)) => {
                if let Some(field) = field.as_ref() {
                    let value = quick_xml::escape::unescape(&text.decode()?)?.into_owned();
                    fields.entry(field.clone()).or_default().push(value);
                }
            }
            Ok(Event::End(_)) => field = None,
            Ok(Event::DocType(_)) => anyhow::bail!("ONVIF discovery XML cannot contain a doctype"),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid ONVIF discovery XML"),
        }
    }
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_targets_the_onvif_network_video_type() {
        let value = probe(Uuid::nil());
        assert!(value.contains("dn:NetworkVideoTransmitter"));
        assert!(value.contains("urn:uuid:00000000-0000-0000-0000-000000000000"));
    }

    #[test]
    fn parses_only_service_addresses_owned_by_the_responder() {
        let xml = r#"<e:Envelope xmlns:e="http://www.w3.org/2003/05/soap-envelope"><e:Body><ProbeMatches><ProbeMatch><EndpointReference><Address>urn:uuid:camera-1</Address></EndpointReference><Scopes>onvif://www.onvif.org/name/Driveway onvif://www.onvif.org/type/video_encoder</Scopes><XAddrs>http://10.0.0.20/onvif/device_service http://10.0.0.99/private</XAddrs></ProbeMatch></ProbeMatches></e:Body></e:Envelope>"#;
        let camera =
            parse_response(xml, "10.0.0.20:3702".parse().expect("source")).expect("camera");
        assert_eq!(camera.endpoint_reference, "urn:uuid:camera-1");
        assert_eq!(camera.device_service.host_str(), Some("10.0.0.20"));
        assert_eq!(camera.scopes.len(), 2);
        assert!(parse_response(xml, "10.0.0.30:3702".parse().expect("source")).is_err());
    }
}

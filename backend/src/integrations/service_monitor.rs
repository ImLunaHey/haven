use anyhow::{Context, Result, bail};
use reqwest::{Client, RequestBuilder};
use serde_json::Value;

use crate::{
    config::{ServiceKind, ServiceTargetConfig},
    domain::CapabilityKind,
    integrations::ObservedCapability,
};

mod capabilities;
mod json_fallbacks;
mod json_parsers;
mod metadata;
mod qbittorrent;
mod request_builders;
mod text_responses;
mod urls;
use capabilities::{boolean, text};
pub use metadata::domain;
use metadata::{manufacturer, model};
use text_responses::{parse_metrics, parse_plex};

const MAX_RESPONSE_BYTES: usize = 1_048_576;

#[derive(Debug, Clone)]
pub struct ServiceSample {
    pub protocol: &'static str,
    pub manufacturer: &'static str,
    pub model: &'static str,
    pub observations: Vec<ObservedCapability>,
}

pub async fn poll(client: &Client, target: &ServiceTargetConfig) -> Result<ServiceSample> {
    if target.kind == ServiceKind::Qbittorrent {
        return qbittorrent::poll(client, target).await;
    }
    let (request, format) = request(client, target)?;
    let response = request
        .send()
        .await
        .with_context(|| format!("{} request failed", domain(target.kind)))?
        .error_for_status()
        .with_context(|| format!("{} returned an error response", domain(target.kind)))?;
    let bytes = response.bytes().await.context("could not read response")?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        bail!("service response exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    let observations = match format {
        ResponseFormat::Json => {
            let value: Value = serde_json::from_slice(&bytes).context("invalid JSON response")?;
            parse_json(target.kind, &value)
        }
        ResponseFormat::Text => parse_metrics(&String::from_utf8_lossy(&bytes)),
        ResponseFormat::PlexXml => parse_plex(&String::from_utf8_lossy(&bytes)),
        ResponseFormat::PlainText => vec![
            boolean(CapabilityKind::Connectivity, true),
            text(
                CapabilityKind::Text,
                String::from_utf8_lossy(&bytes)
                    .trim()
                    .chars()
                    .take(256)
                    .collect(),
            ),
        ],
    };
    Ok(ServiceSample {
        protocol: domain(target.kind),
        manufacturer: manufacturer(target.kind),
        model: model(target.kind),
        observations,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ResponseFormat {
    Json,
    Text,
    PlexXml,
    PlainText,
}

fn request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<(RequestBuilder, ResponseFormat)> {
    if let Some(request) = request_builders::build_personal_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_travel_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_energy_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_environment_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_weather_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_community_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_media_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_infrastructure_request(client, target)? {
        return Ok(request);
    }
    if let Some(request) = request_builders::build_observability_request(client, target)? {
        return Ok(request);
    }
    bail!("unsupported service request kind: {:?}", target.kind)
}

fn parse_json(kind: ServiceKind, value: &Value) -> Vec<ObservedCapability> {
    json_parsers::parse(kind, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            id: "service".into(),
            name: "Service".into(),
            kind,
            base_url: "https://service.example.test/root".into(),
            token: "token".into(),
            username: "haven".into(),
            password: "secret".into(),
        }
    }

    #[test]
    fn every_service_builds_an_authenticated_bounded_request() {
        let client = Client::new();
        for kind in request_builders::ALL_SERVICE_KINDS.iter().copied() {
            let (request, _) = request(&client, &target(kind)).unwrap();
            let request = request.build().unwrap();
            assert!(request.url().has_host(), "{} URL", domain(kind));
            assert!(
                request.url().as_str().len() < 2_500,
                "{} URL bound",
                domain(kind)
            );
        }
    }

    #[test]
    fn parses_representative_service_payloads() {
        let servarr = parse_json(
            ServiceKind::Sonarr,
            &serde_json::json!({"version":"4.0.1","branch":"main"}),
        );
        assert_eq!(servarr.len(), 3);
        let pihole = parse_json(
            ServiceKind::PiHole,
            &serde_json::json!({"status":"enabled","dns_queries_today":120,"ads_percentage_today":35.0}),
        );
        assert_eq!(pihole.len(), 4);
        let met = parse_json(
            ServiceKind::MetNo,
            &serde_json::json!({"properties":{"timeseries":[{"data":{"instant":{"details":{"air_temperature":12.5,"relative_humidity":70.0,"air_pressure_at_sea_level":1012.0,"wind_speed":2.3}}}}]}}),
        );
        assert_eq!(met.len(), 5);
        let environment = parse_json(
            ServiceKind::Airgradient,
            &serde_json::json!({"temperature":21.4,"humidity":48,"co2":612,"pm02":4}),
        );
        assert_eq!(environment.len(), 4);
    }

    #[tokio::test]
    async fn poll_executes_and_parses_a_real_http_exchange() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 2_048];
            let length = stream.read(&mut request).await.unwrap();
            let request = String::from_utf8_lossy(&request[..length]);
            assert!(request.starts_with("GET /api/v3/system/status HTTP/1.1"));
            assert!(request.to_ascii_lowercase().contains("x-api-key: token"));
            let body = r#"{"version":"4.0.1","branch":"main"}"#;
            stream
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .await
                    .unwrap();
        });

        let mut target = target(ServiceKind::Sonarr);
        target.base_url = format!("http://{address}");
        let sample = poll(&Client::new(), &target).await.unwrap();
        assert_eq!(sample.protocol, "sonarr");
        assert_eq!(sample.observations.len(), 3);
        server.await.unwrap();
    }
}

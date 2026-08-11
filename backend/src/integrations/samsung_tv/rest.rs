use super::{SamsungTvApp, SamsungTvCandidate, SamsungTvDevice};
use anyhow::{Context, Result, ensure};
use futures::StreamExt;
use reqwest::{Client, Url};
use serde::Deserialize;
use uuid::Uuid;

const MAX_RESPONSE_BYTES: usize = 512 * 1024;

#[derive(Debug, Deserialize)]
struct Envelope {
    id: Option<String>,
    name: Option<String>,
    device: DeviceInfo,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct DeviceInfo {
    id: Option<String>,
    name: Option<String>,
    model: Option<String>,
    model_name: Option<String>,
    firmware_version: Option<String>,
    network_type: Option<String>,
    resolution: Option<String>,
    wifi_mac: Option<String>,
    power_state: Option<String>,
    frame_tv_support: Option<String>,
}

pub(super) async fn probe(
    candidate: &SamsungTvCandidate,
    timeout_seconds: u64,
) -> Result<SamsungTvDevice> {
    let client = client(timeout_seconds)?;
    let ports = if candidate.port == 0 {
        vec![8002, 8001]
    } else {
        vec![candidate.port]
    };
    let mut last_error = None;
    for port in ports {
        match request(&client, &candidate.host, port).await {
            Ok(envelope) => return Ok(map(candidate, port, envelope)),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Samsung TV did not expose its local API")))
}

pub(super) async fn refresh(
    device: &SamsungTvDevice,
    timeout_seconds: u64,
) -> Result<SamsungTvDevice> {
    probe(
        &SamsungTvCandidate {
            configured_id: Some(device.id.clone()),
            configured_name: Some(device.name.clone()),
            host: device.host.clone(),
            port: device.port,
            mac: device.mac.clone(),
        },
        timeout_seconds,
    )
    .await
    .map(|mut refreshed| {
        refreshed.authorized = device.authorized;
        refreshed.apps = device.apps.clone();
        refreshed
    })
}

fn client(timeout_seconds: u64) -> Result<Client> {
    Client::builder()
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(timeout_seconds))
        .user_agent("Haven Samsung TV integration")
        .build()
        .context("could not create Samsung TV HTTP client")
}

async fn request(client: &Client, host: &str, port: u16) -> Result<Envelope> {
    let scheme = if port == 8002 { "https" } else { "http" };
    let url = Url::parse(&format!("{scheme}://{host}:{port}/api/v2/"))?;
    let response = client.get(url).send().await?.error_for_status()?;
    ensure!(
        response
            .content_length()
            .is_none_or(|length| length <= MAX_RESPONSE_BYTES as u64),
        "Samsung TV response is too large"
    );
    let mut bytes = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        ensure!(
            bytes.len() + chunk.len() <= MAX_RESPONSE_BYTES,
            "Samsung TV response is too large"
        );
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).context("Samsung TV returned invalid device information")
}

fn map(candidate: &SamsungTvCandidate, port: u16, envelope: Envelope) -> SamsungTvDevice {
    let reported_id = envelope.device.id.as_deref().or(envelope.id.as_deref());
    let id = candidate
        .configured_id
        .clone()
        .unwrap_or_else(|| stable_id(reported_id, &candidate.host));
    let name = candidate
        .configured_name
        .clone()
        .or(envelope.device.name)
        .or(envelope.name)
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Samsung TV".into());
    SamsungTvDevice {
        id,
        name,
        host: candidate.host.clone(),
        port,
        mac: candidate.mac.clone().or(envelope.device.wifi_mac),
        model: envelope.device.model_name.or(envelope.device.model),
        software_version: envelope.device.firmware_version,
        network_type: envelope.device.network_type,
        resolution: envelope.device.resolution,
        frame_tv: envelope
            .device
            .frame_tv_support
            .as_deref()
            .is_some_and(|value| value.eq_ignore_ascii_case("true")),
        power_on: envelope
            .device
            .power_state
            .as_deref()
            .is_none_or(|value| value.eq_ignore_ascii_case("on")),
        authorized: false,
        apps: Vec::<SamsungTvApp>::new(),
    }
}

fn stable_id(reported: Option<&str>, host: &str) -> String {
    let reported = reported.unwrap_or_default().trim_start_matches("uuid:");
    if !reported.is_empty()
        && reported.len() <= 128
        && reported
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return reported.to_ascii_lowercase();
    }
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!("samsung-tv://{host}").as_bytes(),
    )
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[tokio::test]
    async fn reads_and_maps_the_bounded_local_device_api() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = [0_u8; 1024];
            let read = stream.read(&mut request).await.expect("read");
            assert!(String::from_utf8_lossy(&request[..read]).starts_with("GET /api/v2/"));
            let body = r#"{"id":"uuid:tv-123","name":"Lounge TV","device":{"modelName":"QN90","firmwareVersion":"1402","networkType":"wired","resolution":"3840x2160","wifiMac":"00:11:22:aa:bb:cc","PowerState":"on","FrameTVSupport":"false"}}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.expect("write");
        });
        let candidate = SamsungTvCandidate {
            configured_id: None,
            configured_name: None,
            host: "127.0.0.1".into(),
            port: address.port(),
            mac: None,
        };
        let device = probe(&candidate, 2).await.expect("probe");
        assert_eq!(device.id, "tv-123");
        assert_eq!(device.model.as_deref(), Some("QN90"));
        assert!(device.power_on);
        server.await.expect("server");
    }

    #[test]
    fn unsafe_reported_identifiers_get_a_stable_opaque_fallback() {
        let first = stable_id(Some("../tv"), "10.0.0.42");
        assert_eq!(first, stable_id(None, "10.0.0.42"));
        assert_ne!(first, stable_id(None, "10.0.0.43"));
    }
}

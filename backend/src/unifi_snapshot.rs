use crate::{
    AppState,
    config::UnifiConfig,
    domain::{CameraDevice, CameraEvent, NetworkOverview, ProtectManagementAccess},
    integrations::{unifi, unifi_protect},
    unifi_client,
};
use chrono::{Duration, Utc};

pub(crate) struct UnifiSnapshot {
    pub(crate) readings: Vec<unifi::PoeReading>,
    pub(crate) network: NetworkOverview,
    pub(crate) cameras: Vec<CameraDevice>,
    pub(crate) camera_events: Vec<CameraEvent>,
    pub(crate) protect_status: String,
    pub(crate) protect_management_access: ProtectManagementAccess,
}

pub(crate) async fn fetch_shared_snapshot(
    state: &AppState,
    config: &UnifiConfig,
) -> anyhow::Result<UnifiSnapshot> {
    let (client, base) = unifi_client::shared_authenticated_client(state, config).await?;
    let result = fetch_snapshot_with_client(config, &client, &base).await;
    if result.is_err() {
        *state.unifi_session.lock().await = None;
    }
    result
}

#[cfg(test)]
async fn fetch_snapshot(config: &UnifiConfig) -> anyhow::Result<UnifiSnapshot> {
    let (client, base) = unifi_client::authenticated_client(config).await?;
    fetch_snapshot_with_client(config, &client, &base).await
}

async fn fetch_snapshot_with_client(
    config: &UnifiConfig,
    client: &reqwest::Client,
    base: &str,
) -> anyhow::Result<UnifiSnapshot> {
    let device_payload = unifi_client::fetch_payload(client, base, config, "device").await?;
    let client_payload = unifi_client::fetch_payload(client, base, config, "sta").await?;
    let readings = unifi::parse_poe_readings(&device_payload)?;
    let network = parse_network(&device_payload, &client_payload)?;
    let (cameras, protect_status, protect_management_access) =
        fetch_protect_cameras(config, client, base, &network).await?;
    let camera_events = fetch_protect_events(
        config,
        client,
        base,
        &cameras,
        protect_status == "connected",
    )
    .await?;
    Ok(UnifiSnapshot {
        readings,
        network,
        cameras,
        camera_events,
        protect_status,
        protect_management_access,
    })
}

fn parse_network(device_payload: &[u8], client_payload: &[u8]) -> anyhow::Result<NetworkOverview> {
    let data = unifi::parse_network_data(device_payload, client_payload)?;
    Ok(NetworkOverview {
        generated_at: Utc::now(),
        status: "connected".into(),
        total_poe_power_w: data.devices.iter().map(|device| device.poe_power_w).sum(),
        download_bps: data.clients.iter().map(|client| client.download_bps).sum(),
        upload_bps: data.clients.iter().map(|client| client.upload_bps).sum(),
        devices: data.devices,
        clients: data.clients,
    })
}

async fn fetch_protect_cameras(
    config: &UnifiConfig,
    client: &reqwest::Client,
    base: &str,
    network: &NetworkOverview,
) -> anyhow::Result<(Vec<CameraDevice>, String, ProtectManagementAccess)> {
    if !config.protect_enabled {
        return Ok((vec![], "disabled".into(), ProtectManagementAccess::Unknown));
    }
    let request = authenticated_request(
        client.get(format!("{base}/proxy/protect/api/bootstrap")),
        config,
    );
    match request.send().await {
        Ok(response) if response.status().is_success() => {
            let payload = response.bytes().await?;
            let access = unifi_protect::parse_management_access(&payload)
                .unwrap_or(ProtectManagementAccess::Unknown);
            match unifi_protect::parse_cameras(&payload, network) {
                Ok(cameras) => Ok((cameras, "connected".into(), access)),
                Err(error) => {
                    tracing::warn!(%error, "UniFi Protect camera parsing failed");
                    Ok((vec![], "error".into(), ProtectManagementAccess::Unknown))
                }
            }
        }
        Ok(response) => {
            tracing::warn!(status = %response.status(), "UniFi Protect is unavailable");
            Ok((
                vec![],
                "unavailable".into(),
                ProtectManagementAccess::Unknown,
            ))
        }
        Err(error) => {
            tracing::warn!(%error, "UniFi Protect polling failed");
            Ok((
                vec![],
                "unavailable".into(),
                ProtectManagementAccess::Unknown,
            ))
        }
    }
}

async fn fetch_protect_events(
    config: &UnifiConfig,
    client: &reqwest::Client,
    base: &str,
    cameras: &[CameraDevice],
    enabled: bool,
) -> anyhow::Result<Vec<CameraEvent>> {
    if !enabled {
        return Ok(vec![]);
    }
    let end = Utc::now() + Duration::minutes(1);
    let start = end - Duration::hours(24);
    let request = authenticated_request(
        client
            .get(format!("{base}/proxy/protect/api/events"))
            .query(&[
                ("start", start.timestamp_millis().to_string()),
                ("end", end.timestamp_millis().to_string()),
                ("limit", "500".into()),
            ]),
        config,
    );
    match request.send().await {
        Ok(response) if response.status().is_success() => {
            let payload = response.bytes().await?;
            Ok(
                unifi_protect::parse_events(&payload, cameras).unwrap_or_else(|error| {
                    tracing::warn!(%error, "UniFi Protect event parsing failed");
                    vec![]
                }),
            )
        }
        Ok(response) => {
            tracing::warn!(status = %response.status(), "UniFi Protect events are unavailable");
            Ok(vec![])
        }
        Err(error) => {
            tracing::warn!(%error, "UniFi Protect event polling failed");
            Ok(vec![])
        }
    }
}

fn authenticated_request(
    request: reqwest::RequestBuilder,
    config: &UnifiConfig,
) -> reqwest::RequestBuilder {
    if config.api_key.trim().is_empty() {
        request
    } else {
        request.header("X-API-Key", config.api_key.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, http::HeaderMap, routing::get};

    #[tokio::test]
    async fn client_reads_network_power_and_protect_cameras() {
        async fn devices(headers: HeaderMap) -> Json<serde_json::Value> {
            assert_api_key(&headers);
            Json(serde_json::json!({"data":[{
                "mac":"AA:BB:CC:DD:EE:FF", "name":"Office Switch",
                "port_table":[{"port_idx":4,"name":"Office AP","poe_power":"7.25"}]
            }]}))
        }
        async fn clients(headers: HeaderMap) -> Json<serde_json::Value> {
            assert_api_key(&headers);
            Json(serde_json::json!({"data":[{
                "mac":"00:11:22:33:44:55", "hostname":"Office Mac", "is_wired":true
            }]}))
        }
        async fn protect(headers: HeaderMap) -> Json<serde_json::Value> {
            assert_api_key(&headers);
            Json(serde_json::json!({"cameras":[{
                "id":"camera-1", "name":"Office Camera", "marketName":"G5 Flex",
                "isConnected":true,
                "channels":[{"id":0,"name":"High","width":2688,"height":1512,"fps":30}]
            }]}))
        }
        let app = Router::new()
            .route("/proxy/network/api/s/default/stat/device", get(devices))
            .route("/proxy/network/api/s/default/stat/sta", get(clients))
            .route("/proxy/protect/api/bootstrap", get(protect));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener");
        let address = listener.local_addr().expect("listener address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("test server");
        });
        let config = UnifiConfig {
            enabled: true,
            base_url: format!("http://{address}"),
            api_key: "test-key".into(),
            verify_tls: true,
            ..UnifiConfig::default()
        };

        let snapshot = fetch_snapshot(&config).await.expect("UniFi snapshot");

        assert_eq!(snapshot.readings[0].name, "Office AP");
        assert_eq!(snapshot.readings[0].power_w, 7.25);
        assert_eq!(snapshot.network.clients[0].name, "Office Mac");
        assert_eq!(snapshot.cameras[0].name, "Office Camera");
        assert_eq!(snapshot.protect_status, "connected");
    }

    fn assert_api_key(headers: &HeaderMap) {
        assert_eq!(
            headers
                .get("x-api-key")
                .and_then(|value| value.to_str().ok()),
            Some("test-key")
        );
    }
}

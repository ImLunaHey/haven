use std::time::Duration;

use futures::{StreamExt, stream};
use reqwest::{Method, StatusCode, Url};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use thiserror::Error;

mod placement;

pub use placement::DevicePlacement;

const API_ROOT: &str = "https://api.smartthings.com/";
const API_VERSION: &str = "20250122";
const MAX_RESPONSE_BYTES: usize = 2 * 1_048_576;
const MAX_PAGES: usize = 20;
const MAX_DEVICES: usize = 500;
const STATUS_CONCURRENCY: usize = 8;

#[derive(Debug, Error)]
pub enum SmartThingsError {
    #[error("SmartThings credentials were rejected")]
    Authentication,
    #[error("SmartThings access is missing a required permission")]
    Forbidden,
    #[error("SmartThings rate limit was reached")]
    RateLimited,
    #[error("SmartThings returned HTTP {0}")]
    Http(StatusCode),
    #[error("SmartThings request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("SmartThings returned an invalid response: {0}")]
    InvalidResponse(String),
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    root: Url,
    access_token: String,
}

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub device: Device,
    pub status: Value,
    pub online: bool,
    pub placement: DevicePlacement,
}

#[derive(Debug)]
pub struct DeviceBatch {
    pub devices: Vec<DeviceSnapshot>,
    pub placement_warning: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub device_id: String,
    pub name: String,
    pub label: Option<String>,
    pub manufacturer_name: Option<String>,
    pub presentation_id: Option<String>,
    pub location_id: Option<String>,
    pub room_id: Option<String>,
    #[serde(default)]
    pub components: Vec<Component>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Component {
    pub id: String,
    #[serde(default)]
    pub capabilities: Vec<AdvertisedCapability>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdvertisedCapability {
    pub id: String,
}

#[derive(Debug, Deserialize)]
struct DevicePage {
    #[serde(default)]
    items: Vec<Device>,
    #[serde(default, rename = "_links")]
    links: Links,
}

#[derive(Debug, Default, Deserialize)]
struct Links {
    next: Option<Link>,
}

#[derive(Debug, Deserialize)]
struct Link {
    href: String,
}

#[derive(Debug, Deserialize)]
struct Health {
    state: String,
}

#[derive(Debug, Serialize)]
struct Commands<'a> {
    commands: [CommandPayload<'a>; 1],
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CommandPayload<'a> {
    component: &'a str,
    capability: &'a str,
    command: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    arguments: Option<&'a [Value]>,
}

impl Client {
    pub fn new(access_token: &str, timeout_seconds: u64) -> Result<Self, SmartThingsError> {
        Self::with_root(access_token, timeout_seconds, API_ROOT)
    }

    fn with_root(
        access_token: &str,
        timeout_seconds: u64,
        root: &str,
    ) -> Result<Self, SmartThingsError> {
        let root = Url::parse(root)
            .map_err(|error| SmartThingsError::InvalidResponse(error.to_string()))?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_seconds))
            .user_agent(concat!("Haven/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            http,
            root,
            access_token: access_token.trim().to_owned(),
        })
    }

    pub async fn devices(&self) -> Result<DeviceBatch, SmartThingsError> {
        let devices = self.device_inventory().await?;
        let placements = self.placement_catalog().await;
        let placement_warning = placements.warning().map(str::to_owned);
        let snapshots = stream::iter(devices.into_iter().map(|device| {
            let placement = placements.for_device(&device);
            async move {
                let device_id = device.device_id.clone();
                let status_path = format!("v1/devices/{device_id}/status");
                let health_path = format!("v1/devices/{device_id}/health");
                let (status, health) = tokio::try_join!(
                    self.get::<Value>(&status_path),
                    self.get::<Health>(&health_path)
                )?;
                Ok::<_, SmartThingsError>(DeviceSnapshot {
                    device,
                    status,
                    online: health.state.eq_ignore_ascii_case("ONLINE"),
                    placement,
                })
            }
        }))
        .buffer_unordered(STATUS_CONCURRENCY)
        .collect::<Vec<_>>()
        .await;
        Ok(DeviceBatch {
            devices: snapshots.into_iter().collect::<Result<_, _>>()?,
            placement_warning,
        })
    }

    pub async fn command(
        &self,
        device_id: &str,
        component: &str,
        capability: &str,
        command: &str,
        arguments: Option<&[Value]>,
    ) -> Result<(), SmartThingsError> {
        let body = Commands {
            commands: [CommandPayload {
                component,
                capability,
                command,
                arguments,
            }],
        };
        let path = format!("v1/devices/{device_id}/commands");
        let _: Value = self.request(Method::POST, &path, Some(&body)).await?;
        Ok(())
    }

    async fn device_inventory(&self) -> Result<Vec<Device>, SmartThingsError> {
        let mut next = Some(
            self.root
                .join("v1/devices")
                .map_err(|error| SmartThingsError::InvalidResponse(error.to_string()))?,
        );
        let mut devices = Vec::new();
        for _ in 0..MAX_PAGES {
            let Some(url) = next.take() else {
                return Ok(devices);
            };
            self.validate_page_url(&url)?;
            let page: DevicePage = self.request_url(Method::GET, url, None::<&()>).await?;
            if devices.len().saturating_add(page.items.len()) > MAX_DEVICES {
                return Err(SmartThingsError::InvalidResponse(format!(
                    "device inventory exceeded {MAX_DEVICES} entries"
                )));
            }
            devices.extend(page.items);
            next = page
                .links
                .next
                .map(|link| {
                    Url::parse(&link.href)
                        .map_err(|error| SmartThingsError::InvalidResponse(error.to_string()))
                })
                .transpose()?;
        }
        if next.is_some() {
            return Err(SmartThingsError::InvalidResponse(format!(
                "device inventory exceeded {MAX_PAGES} pages"
            )));
        }
        Ok(devices)
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, SmartThingsError> {
        self.request::<T, ()>(Method::GET, path, None).await
    }

    async fn request<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, SmartThingsError> {
        let url = self
            .root
            .join(path)
            .map_err(|error| SmartThingsError::InvalidResponse(error.to_string()))?;
        self.request_url(method, url, body).await
    }

    async fn request_url<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        url: Url,
        body: Option<&B>,
    ) -> Result<T, SmartThingsError> {
        self.validate_page_url(&url)?;
        let mut request = self
            .http
            .request(method, url)
            .bearer_auth(&self.access_token)
            .header(
                "Accept",
                format!("application/vnd.smartthings+json;v={API_VERSION}"),
            );
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().await?;
        match response.status() {
            StatusCode::UNAUTHORIZED => return Err(SmartThingsError::Authentication),
            StatusCode::FORBIDDEN => return Err(SmartThingsError::Forbidden),
            StatusCode::TOO_MANY_REQUESTS => return Err(SmartThingsError::RateLimited),
            status if !status.is_success() => return Err(SmartThingsError::Http(status)),
            _ => {}
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
        {
            return Err(SmartThingsError::InvalidResponse(format!(
                "payload exceeded {MAX_RESPONSE_BYTES} bytes"
            )));
        }
        let bytes = response.bytes().await?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            return Err(SmartThingsError::InvalidResponse(format!(
                "payload exceeded {MAX_RESPONSE_BYTES} bytes"
            )));
        }
        serde_json::from_slice(&bytes)
            .map_err(|error| SmartThingsError::InvalidResponse(error.to_string()))
    }

    fn validate_page_url(&self, url: &Url) -> Result<(), SmartThingsError> {
        if url.scheme() != self.root.scheme()
            || url.host_str() != self.root.host_str()
            || url.port_or_known_default() != self.root.port_or_known_default()
        {
            return Err(SmartThingsError::InvalidResponse(
                "pagination URL changed provider origin".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn inventory_is_bounded_and_sends_versioned_bearer_requests() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let root = format!("http://{address}/");
        let next = format!("{root}v1/devices?max=1&page=2");
        let server = tokio::spawn(async move {
            for body in [
                format!(
                    r#"{{"items":[{{"deviceId":"one","name":"plug","components":[]}}],"_links":{{"next":{{"href":"{next}"}}}}}}"#
                ),
                r#"{"items":[{"deviceId":"two","name":"lamp","components":[]}]}"#.into(),
            ] {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = vec![0; 8_192];
                let length = socket.read(&mut request).await.unwrap();
                let request = String::from_utf8_lossy(&request[..length]).to_ascii_lowercase();
                assert!(request.starts_with("get /v1/devices"));
                assert!(request.contains("authorization: bearer secret-token"));
                assert!(request.contains("accept: application/vnd.smartthings+json;v=20250122"));
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(response.as_bytes()).await.unwrap();
            }
        });
        let client = Client::with_root("secret-token", 5, &root).unwrap();
        let devices = client.device_inventory().await.unwrap();
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[1].device_id, "two");
        server.await.unwrap();
    }

    #[test]
    fn pagination_cannot_leave_the_provider_origin() {
        let client = Client::with_root("secret", 5, "https://api.smartthings.com/").unwrap();
        let hostile = Url::parse("https://example.invalid/v1/devices?page=2").unwrap();
        assert!(client.validate_page_url(&hostile).is_err());
    }
}

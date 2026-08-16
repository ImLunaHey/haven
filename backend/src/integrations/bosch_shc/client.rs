use std::time::Duration;

use futures::StreamExt;
use reqwest::{Method, StatusCode, Url};
use serde_json::{Value, json};
use thiserror::Error;

use crate::config::BoschShcControllerConfig;

use super::{Command, DeviceSnapshot, ServiceSnapshot};

const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const MAX_DEVICES: usize = 512;
const MAX_SERVICES: usize = 128;

#[derive(Debug, Error)]
pub enum BoschShcError {
    #[error("Bosch controller requires pairing")]
    Authentication,
    #[error("Bosch controller was not found")]
    NotFound,
    #[error("Bosch controller returned HTTP {0}")]
    Http(StatusCode),
    #[error("Bosch controller request failed")]
    Request,
    #[error("Bosch controller returned an invalid response: {0}")]
    InvalidResponse(String),
    #[error("Bosch controller rejected the operation: {0}")]
    Rejected(String),
}

#[derive(Debug, Clone)]
pub struct ControllerInventory {
    pub config_id: String,
    pub identity: String,
    pub name: String,
    pub model: String,
    pub firmware: Option<String>,
    pub devices: Vec<DeviceSnapshot>,
    pub skipped_devices: usize,
}

#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    api: Url,
    events: Url,
    config_id: String,
    configured_name: String,
}

impl Client {
    pub fn new(
        config: &BoschShcControllerConfig,
        timeout_seconds: u64,
    ) -> Result<Self, BoschShcError> {
        let host = controller_host(&config.host)?;
        let root = reqwest::Certificate::from_pem(include_bytes!("bosch_root_ca.pem"))
            .map_err(|_| BoschShcError::Request)?;
        let identity_pem = format!(
            "{}\n{}",
            config.client_certificate.trim(),
            config.client_private_key.trim()
        );
        let identity = reqwest::Identity::from_pem(identity_pem.as_bytes())
            .map_err(|_| BoschShcError::Authentication)?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_seconds))
            .redirect(reqwest::redirect::Policy::none())
            .tls_certs_only([root])
            .tls_danger_accept_invalid_hostnames(true)
            .identity(identity)
            .build()
            .map_err(|_| BoschShcError::Request)?;
        Ok(Self {
            http,
            api: Url::parse(&format!("https://{host}:8444/smarthome/"))
                .map_err(|_| BoschShcError::Request)?,
            events: Url::parse(&format!("https://{host}:8444/remote/json-rpc"))
                .map_err(|_| BoschShcError::Request)?,
            config_id: config.id.clone(),
            configured_name: config.name.clone(),
        })
    }

    pub async fn inventory(&self) -> Result<ControllerInventory, BoschShcError> {
        let info = self.request_json(Method::GET, "information", None).await?;
        let identity = controller_identity(&info).ok_or_else(|| {
            BoschShcError::InvalidResponse("controller information has no stable identity".into())
        })?;
        let values = self.request_json(Method::GET, "devices", None).await?;
        let entries = values.as_array().ok_or_else(|| {
            BoschShcError::InvalidResponse("device inventory is not an array".into())
        })?;
        if entries.len() > MAX_DEVICES {
            return Err(BoschShcError::InvalidResponse(
                "device inventory exceeds the 512-device limit".into(),
            ));
        }
        let mut devices = Vec::new();
        let mut skipped_devices = 0;
        for entry in entries {
            let mut device = match DeviceSnapshot::from_value(&self.config_id, &identity, entry) {
                Ok(device) => device,
                Err(_) => {
                    skipped_devices += 1;
                    continue;
                }
            };
            match self.services(&device.id).await {
                Ok(services) => device.services = services,
                Err(error) => {
                    device.available = false;
                    tracing::warn!(%error, device = %device.id, controller = %self.config_id, "Bosch device services could not be refreshed");
                }
            }
            devices.push(device);
        }
        self.add_domain_devices(&identity, &mut devices).await;
        Ok(ControllerInventory {
            config_id: self.config_id.clone(),
            identity,
            name: self.configured_name.clone(),
            model: info
                .get("hardwareVersion")
                .and_then(Value::as_str)
                .unwrap_or("Bosch Smart Home Controller")
                .into(),
            firmware: info
                .get("softwareVersion")
                .or_else(|| info.get("firmwareVersion"))
                .and_then(Value::as_str)
                .map(str::to_owned),
            devices,
            skipped_devices,
        })
    }

    async fn services(
        &self,
        device_id: &str,
    ) -> Result<std::collections::HashMap<String, ServiceSnapshot>, BoschShcError> {
        let path = format!("devices/{}/services", urlencoding::encode(device_id));
        let value = self.request_json(Method::GET, &path, None).await?;
        let entries = value.as_array().ok_or_else(|| {
            BoschShcError::InvalidResponse("device services are not an array".into())
        })?;
        if entries.len() > MAX_SERVICES {
            return Err(BoschShcError::InvalidResponse(
                "device services exceed the 128-service limit".into(),
            ));
        }
        Ok(entries
            .iter()
            .filter_map(|entry| {
                let id = entry.get("id")?.as_str()?.to_owned();
                let state = entry.get("state").cloned().unwrap_or_else(|| json!({}));
                Some((id.clone(), ServiceSnapshot { id, state }))
            })
            .collect())
    }

    async fn add_domain_devices(&self, identity: &str, devices: &mut Vec<DeviceSnapshot>) {
        if let Ok(state) = self
            .request_json(Method::GET, "intrusion/states/system", None)
            .await
        {
            devices.push(domain_device(
                &self.config_id,
                identity,
                "intrusion-system",
                "Intrusion alarm",
                "IntrusionSystem",
                state,
            ));
        }
        if let Ok(state) = self.request_json(Method::GET, "wateralarm", None).await {
            devices.push(domain_device(
                &self.config_id,
                identity,
                "water-alarm-system",
                "Water alarm",
                "WaterAlarmSystem",
                state,
            ));
        }
    }

    pub async fn command(&self, command: &Command) -> Result<DeviceSnapshot, BoschShcError> {
        match command {
            Command::ServiceState {
                device_id,
                service_id,
                state,
            } => {
                let path = format!(
                    "devices/{}/services/{}/state",
                    urlencoding::encode(device_id),
                    urlencoding::encode(service_id)
                );
                self.request_json(Method::PUT, &path, Some(state)).await?;
                let state_path = format!(
                    "devices/{}/services/{}/state",
                    urlencoding::encode(device_id),
                    urlencoding::encode(service_id)
                );
                let confirmed = self.request_json(Method::GET, &state_path, None).await?;
                let info = self
                    .request_json(
                        Method::GET,
                        &format!("devices/{}", urlencoding::encode(device_id)),
                        None,
                    )
                    .await?;
                let identity = controller_identity(
                    &self.request_json(Method::GET, "information", None).await?,
                )
                .ok_or_else(|| {
                    BoschShcError::InvalidResponse("controller identity is unavailable".into())
                })?;
                let mut device = DeviceSnapshot::from_value(&self.config_id, &identity, &info)?;
                device.services.insert(
                    service_id.clone(),
                    ServiceSnapshot {
                        id: service_id.clone(),
                        state: confirmed,
                    },
                );
                Ok(device)
            }
            Command::IntrusionAction(action, body) => {
                self.request_json(
                    Method::POST,
                    &format!("intrusion/actions/{action}"),
                    body.as_ref(),
                )
                .await?;
                let identity = controller_identity(
                    &self.request_json(Method::GET, "information", None).await?,
                )
                .ok_or_else(|| {
                    BoschShcError::InvalidResponse("controller identity is unavailable".into())
                })?;
                let state = self
                    .request_json(Method::GET, "intrusion/states/system", None)
                    .await?;
                Ok(domain_device(
                    &self.config_id,
                    &identity,
                    "intrusion-system",
                    "Intrusion alarm",
                    "IntrusionSystem",
                    state,
                ))
            }
            Command::WaterAlarmMute => {
                self.request_json(Method::POST, "wateralarm/actions/mute", Some(&json!({})))
                    .await?;
                let identity = controller_identity(
                    &self.request_json(Method::GET, "information", None).await?,
                )
                .ok_or_else(|| {
                    BoschShcError::InvalidResponse("controller identity is unavailable".into())
                })?;
                let state = self.request_json(Method::GET, "wateralarm", None).await?;
                Ok(domain_device(
                    &self.config_id,
                    &identity,
                    "water-alarm-system",
                    "Water alarm",
                    "WaterAlarmSystem",
                    state,
                ))
            }
        }
    }

    pub async fn subscribe(&self) -> Result<String, BoschShcError> {
        let body = json!([{"jsonrpc":"2.0","method":"RE/subscribe","params":["com/bosch/sh/remote/*",null]}]);
        let value = self.rpc(&body).await?;
        value
            .pointer("/0/result")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                BoschShcError::InvalidResponse("event subscription returned no poll id".into())
            })
    }

    pub async fn long_poll(
        &self,
        poll_id: &str,
        seconds: u64,
    ) -> Result<Vec<Value>, BoschShcError> {
        let body = json!([{"jsonrpc":"2.0","method":"RE/longPoll","params":[poll_id,seconds]}]);
        let value = self.rpc(&body).await?;
        let result = value.pointer("/0/result").unwrap_or(&value);
        Ok(result.as_array().cloned().unwrap_or_default())
    }

    async fn rpc(&self, body: &Value) -> Result<Value, BoschShcError> {
        let response = self
            .http
            .post(self.events.clone())
            .json(body)
            .send()
            .await
            .map_err(|_| BoschShcError::Request)?;
        parse_response(response).await
    }

    async fn request_json(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, BoschShcError> {
        let url = self
            .api
            .join(path)
            .map_err(|_| BoschShcError::InvalidResponse("invalid controller endpoint".into()))?;
        let mut request = self.http.request(method, url);
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().await.map_err(|_| BoschShcError::Request)?;
        parse_response(response).await
    }
}

pub(crate) fn controller_host(host: &str) -> Result<String, BoschShcError> {
    let address: std::net::IpAddr = host.parse().map_err(|_| {
        BoschShcError::InvalidResponse("controller address is not an IP address".into())
    })?;
    if !crate::config::is_local(address) {
        return Err(BoschShcError::InvalidResponse(
            "controller address is not local".into(),
        ));
    }
    Ok(match address {
        std::net::IpAddr::V4(ip) => ip.to_string(),
        std::net::IpAddr::V6(ip) => format!("[{ip}]"),
    })
}

pub(crate) fn controller_identity(info: &Value) -> Option<String> {
    ["uniqueId", "serialNumber", "serial"]
        .into_iter()
        .find_map(|key| info.get(key)?.as_str().map(str::to_owned))
}

fn domain_device(
    config_id: &str,
    identity: &str,
    id: &str,
    name: &str,
    service_id: &str,
    state: Value,
) -> DeviceSnapshot {
    DeviceSnapshot {
        controller_config_id: config_id.into(),
        controller_identity: identity.into(),
        id: id.into(),
        name: name.into(),
        model: Some("Bosch controller domain".into()),
        serial: None,
        available: true,
        services: [(
            service_id.into(),
            ServiceSnapshot {
                id: service_id.into(),
                state,
            },
        )]
        .into_iter()
        .collect(),
    }
}

async fn parse_response(response: reqwest::Response) -> Result<Value, BoschShcError> {
    match response.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            return Err(BoschShcError::Authentication);
        }
        StatusCode::NOT_FOUND => return Err(BoschShcError::NotFound),
        status if !status.is_success() => return Err(BoschShcError::Http(status)),
        _ => {}
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err(BoschShcError::InvalidResponse(
            "response exceeds the two MiB limit".into(),
        ));
    }
    let mut bytes = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| BoschShcError::Request)?;
        if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
            return Err(BoschShcError::InvalidResponse(
                "response exceeds the two MiB limit".into(),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| BoschShcError::InvalidResponse("response is not valid JSON".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controller_origins_are_locked_to_literal_local_addresses() {
        assert_eq!(controller_host("192.168.1.2").unwrap(), "192.168.1.2");
        assert_eq!(controller_host("fd00::2").unwrap(), "[fd00::2]");
        assert!(controller_host("controller.local").is_err());
        assert!(controller_host("8.8.8.8").is_err());
    }
}

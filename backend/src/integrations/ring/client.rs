use std::collections::HashSet;
use std::time::Duration;

use bytes::Bytes;
use reqwest::{RequestBuilder, StatusCode};
use serde_json::{Value, json};

use crate::config::RingConfig;
use crate::domain::CameraEvent;

use super::{Command, DeviceSnapshot, RingError, RingLoginInput, Token, auth, mapping};

const API: &str = "https://api.ring.com";
const MAX_JSON_BYTES: usize = 4 * 1024 * 1024;
const MAX_IMAGE_BYTES: usize = 24 * 1024 * 1024;

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
}

impl Client {
    pub fn new(timeout_seconds: u64) -> Result<Self, RingError> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .user_agent("Haven/ring-integration")
                .build()?,
        })
    }

    pub async fn login(
        &self,
        input: &RingLoginInput,
        hardware_id: &str,
    ) -> Result<Token, RingError> {
        auth::login(&self.http, input, hardware_id).await
    }

    pub async fn refresh(&self, config: &RingConfig) -> Result<Token, RingError> {
        auth::refresh(&self.http, &config.refresh_token, &config.hardware_id).await
    }

    pub async fn devices(&self, config: &RingConfig) -> Result<Vec<DeviceSnapshot>, RingError> {
        self.session(config).await?;
        let devices = self
            .json(self.get(config, &format!("{API}/clients_api/ring_devices")))
            .await?;
        let dings = self
            .json(self.get(config, &format!("{API}/clients_api/dings/active")))
            .await?;
        mapping::map_account(&devices, &dings)
    }

    pub async fn snapshot(&self, config: &RingConfig, id: &str) -> Result<Bytes, RingError> {
        self.session(config).await?;
        let response = self
            .get(config, &format!("{API}/clients_api/snapshots/image/{id}"))
            .send()
            .await?;
        let status = response.status();
        if !status.is_success() {
            return Err(status_error(status));
        }
        let bytes = response.bytes().await?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(RingError::InvalidResponse("snapshot is too large".into()));
        }
        Ok(bytes)
    }

    pub async fn events(
        &self,
        config: &RingConfig,
        devices: &[DeviceSnapshot],
    ) -> Result<Vec<CameraEvent>, RingError> {
        self.session(config).await?;
        let mut events = Vec::new();
        for device in devices.iter().filter(|device| device.camera).take(32) {
            let history = self
                .json(
                    self.get(
                        config,
                        &format!("{API}/clients_api/doorbots/{}/history", device.id),
                    )
                    .query(&[("limit", 20_u8)]),
                )
                .await?;
            events.extend(super::history::map_history(&history, devices));
        }
        events.sort_by_key(|event| event.started_at);
        let mut seen = HashSet::new();
        events.retain(|event| seen.insert(event.id.clone()));
        if events.len() > 500 {
            events.drain(..events.len() - 500);
        }
        Ok(events)
    }

    pub async fn recording(
        &self,
        config: &RingConfig,
        event_id: &str,
    ) -> Result<reqwest::Response, RingError> {
        if event_id.is_empty()
            || event_id.len() > 100
            || !event_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(RingError::InvalidResponse(
                "invalid recording identity".into(),
            ));
        }
        self.session(config).await?;
        let response = self
            .get(
                config,
                &format!("{API}/clients_api/dings/{event_id}/recording"),
            )
            .send()
            .await?;
        if response.status().is_success() {
            Ok(response)
        } else {
            Err(status_error(response.status()))
        }
    }

    pub async fn command(
        &self,
        config: &RingConfig,
        id: &str,
        family: &str,
        command: Command,
    ) -> Result<(), RingError> {
        self.session(config).await?;
        let request = match command {
            Command::Light(on) => self
                .put(config, &format!("{API}/clients_api/doorbots/{id}/floodlight_light_{}", if on { "on" } else { "off" })),
            Command::Siren(true) => self.put(config, &format!("{API}/clients_api/doorbots/{id}/siren_on?duration=30")),
            Command::Siren(false) => self.put(config, &format!("{API}/clients_api/doorbots/{id}/siren_off")),
            Command::MotionDetection(enabled) => self
                .http
                .patch(format!("{API}/devices/v1/devices/{id}/settings"))
                .bearer_auth(&config.access_token)
                .header("hardware_id", &config.hardware_id)
                .json(&json!({"motion_settings":{"motion_detection_enabled":enabled}})),
            Command::Volume(volume) => {
                let path = if family == "chimes" { "chimes" } else { "doorbots" };
                let key = if family == "chimes" { "chime[settings][volume]" } else { "doorbot[settings][doorbell_volume]" };
                let maximum = if family == "other" { 8.0 } else { 11.0 };
                let provider_volume = (f64::from(volume) * maximum / 100.0).round() as u8;
                self.put(config, &format!("{API}/clients_api/{path}/{id}")).query(&[(key, provider_volume)])
            }
            Command::ChimeSound(kind) => self.post(config, &format!("{API}/clients_api/chimes/{id}/play_sound")).query(&[("kind", kind)]),
            Command::Unlock => self
                .put(config, &format!("{API}/commands/v1/devices/{id}/device_rpc"))
                .json(&json!({"command_name":"device_rpc","request":{"id":uuid::Uuid::new_v4(),"jsonrpc":"2.0","method":"unlock_door","params":{"door_id":0,"user_id":-1}}})),
        };
        let response = request.send().await?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(status_error(response.status()))
        }
    }

    async fn session(&self, config: &RingConfig) -> Result<(), RingError> {
        let response = self
            .post(config, &format!("{API}/clients_api/session"))
            .json(&json!({"device":{"hardware_id":config.hardware_id,"metadata":{"api_version":"11","device_model":"ring-doorbell:Haven/ring-integration"},"os":"android"}}))
            .send()
            .await?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(status_error(response.status()))
        }
    }

    fn get(&self, config: &RingConfig, url: &str) -> RequestBuilder {
        self.http
            .get(url)
            .bearer_auth(&config.access_token)
            .header("hardware_id", &config.hardware_id)
    }
    fn post(&self, config: &RingConfig, url: &str) -> RequestBuilder {
        self.http
            .post(url)
            .bearer_auth(&config.access_token)
            .header("hardware_id", &config.hardware_id)
    }
    fn put(&self, config: &RingConfig, url: &str) -> RequestBuilder {
        self.http
            .put(url)
            .bearer_auth(&config.access_token)
            .header("hardware_id", &config.hardware_id)
            .json(&Value::Null)
    }

    async fn json(&self, request: RequestBuilder) -> Result<Value, RingError> {
        let response = request.send().await?;
        let status = response.status();
        let bytes = response.bytes().await?;
        if !status.is_success() {
            return Err(status_error(status));
        }
        if bytes.len() > MAX_JSON_BYTES {
            return Err(RingError::InvalidResponse("response is too large".into()));
        }
        serde_json::from_slice(&bytes)
            .map_err(|error| RingError::InvalidResponse(error.to_string()))
    }
}

fn status_error(status: StatusCode) -> RingError {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => RingError::Authentication,
        StatusCode::TOO_MANY_REQUESTS => RingError::RateLimited,
        _ => RingError::Http(status),
    }
}

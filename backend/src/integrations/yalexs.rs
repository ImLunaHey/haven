use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::{Method, StatusCode, Url};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use thiserror::Error;

use crate::{
    config::YaleXsConfig,
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const MAX_BYTES: usize = 4 * 1_048_576;
const MAX_DEVICES: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brand {
    August,
    Yale,
}

impl Brand {
    pub fn id(self) -> &'static str {
        match self {
            Self::August => "august",
            Self::Yale => "yale",
        }
    }
    fn api(self) -> &'static str {
        match self {
            Self::August => "https://api-production.august.com/",
            Self::Yale => "https://api.aaecosystem.com/",
        }
    }
    pub fn authorize(self) -> &'static str {
        match self {
            Self::August => "https://auth.august.com/authorization",
            Self::Yale => "https://oauth.aaecosystem.com/authorize",
        }
    }
    fn token(self) -> &'static str {
        match self {
            Self::August => "https://auth.august.com/access_token",
            Self::Yale => "https://oauth.aaecosystem.com/access_token",
        }
    }
    fn api_key(self) -> &'static str {
        match self {
            Self::August => "66814fd9-af2c-426c-9710-b37e7eadfb51",
            Self::Yale => "d16a1029-d823-4b55-a4ce-a769a9b56f0e",
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("account credentials were rejected")]
    Authentication,
    #[error("account permission is insufficient")]
    Forbidden,
    #[error("account rate limit was reached")]
    RateLimited,
    #[error("provider returned HTTP {0}")]
    Http(StatusCode),
    #[error("provider request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("provider returned invalid data: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Deserialize)]
pub struct Token {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    pub expires_in: i64,
}
impl Token {
    pub fn expires_at(&self) -> i64 {
        Utc::now().timestamp().saturating_add(self.expires_in)
    }
}

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub family: Family,
    pub writable: bool,
    pub raw: Value,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Lock,
    Keypad,
    Doorbell,
}

#[derive(Clone)]
pub struct Client {
    brand: Brand,
    http: reqwest::Client,
    root: Url,
}

impl Client {
    pub fn new(brand: Brand, timeout: u64) -> Result<Self, Error> {
        Ok(Self {
            brand,
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout))
                .user_agent(concat!("Haven/", env!("CARGO_PKG_VERSION")))
                .build()?,
            root: Url::parse(brand.api()).map_err(|error| Error::Invalid(error.to_string()))?,
        })
    }
    pub fn authorization_url(&self, config: &YaleXsConfig, state: &str) -> Result<Url, Error> {
        let mut url = Url::parse(self.brand.authorize())
            .map_err(|error| Error::Invalid(error.to_string()))?;
        url.query_pairs_mut()
            .append_pair("client_id", &config.client_id)
            .append_pair("redirect_uri", &config.redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("state", state);
        Ok(url)
    }
    pub async fn exchange(&self, config: &YaleXsConfig, code: &str) -> Result<Token, Error> {
        self.token(
            config,
            &[
                ("code", code),
                ("grant_type", "authorization_code"),
                ("redirect_uri", &config.redirect_uri),
            ],
        )
        .await
    }
    pub async fn refresh(&self, config: &YaleXsConfig) -> Result<Token, Error> {
        self.token(
            config,
            &[
                ("refresh_token", &config.refresh_token),
                ("grant_type", "refresh_token"),
            ],
        )
        .await
    }
    async fn token(&self, config: &YaleXsConfig, fields: &[(&str, &str)]) -> Result<Token, Error> {
        let mut form = fields.to_vec();
        form.push(("client_id", &config.client_id));
        form.push(("client_secret", &config.client_secret));
        decode(
            status(
                self.http
                    .post(self.brand.token())
                    .form(&form)
                    .send()
                    .await?,
            )
            .await?,
        )
        .await
    }
    pub async fn devices(&self, config: &YaleXsConfig) -> Result<Vec<DeviceSnapshot>, Error> {
        let locks: Value = self
            .request(config, Method::GET, "users/locks/mine", None::<&()>)
            .await?;
        let doorbells: Value = match self
            .request(config, Method::GET, "users/doorbells/mine", None::<&()>)
            .await
        {
            Ok(value) => value,
            Err(Error::Forbidden | Error::Http(StatusCode::NOT_FOUND)) => json!({}),
            Err(error) => return Err(error),
        };
        let mut devices = Vec::new();
        for (id, summary) in entries(&locks) {
            if devices.len() >= MAX_DEVICES {
                return Err(Error::Invalid("device inventory too large".into()));
            }
            let detail: Value = self
                .request(
                    config,
                    Method::GET,
                    &format!("locks/{}", safe_id(id)?),
                    None::<&()>,
                )
                .await
                .unwrap_or_else(|_| summary.clone());
            let name = detail
                .get("LockName")
                .or_else(|| summary.get("LockName"))
                .and_then(Value::as_str)
                .unwrap_or("Lock")
                .to_owned();
            let writable = summary
                .get("UserType")
                .or_else(|| detail.get("UserType"))
                .and_then(Value::as_str)
                == Some("superuser");
            devices.push(DeviceSnapshot {
                id: id.into(),
                name: name.clone(),
                model: detail
                    .get("skuNumber")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                family: Family::Lock,
                writable,
                raw: detail.clone(),
            });
            if let Some(keypad) = detail.get("keypad") {
                devices.push(DeviceSnapshot {
                    id: format!("{id}:keypad"),
                    name: format!("{name} Keypad"),
                    model: None,
                    family: Family::Keypad,
                    writable: false,
                    raw: keypad.clone(),
                });
            }
        }
        for (id, summary) in entries(&doorbells) {
            let detail: Value = self
                .request(
                    config,
                    Method::GET,
                    &format!("doorbells/{}", safe_id(id)?),
                    None::<&()>,
                )
                .await
                .unwrap_or_else(|_| summary.clone());
            devices.push(DeviceSnapshot {
                id: id.into(),
                name: detail
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("Doorbell")
                    .into(),
                model: detail.get("type").map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string())
                }),
                family: Family::Doorbell,
                writable: false,
                raw: detail,
            });
        }
        Ok(devices)
    }
    pub async fn activities(&self, config: &YaleXsConfig) -> Result<Vec<Value>, Error> {
        let houses: Value = self
            .request(config, Method::GET, "users/houses/mine", None::<&()>)
            .await?;
        let house_ids = house_ids(&houses);
        let mut activities = Vec::new();
        for house_id in house_ids.into_iter().take(100) {
            let value: Value = self
                .request_with_version(
                    config,
                    Method::GET,
                    &format!("houses/{}/activities?limit=50", safe_id(&house_id)?),
                    "4.0.0",
                    None::<&()>,
                )
                .await?;
            let values = value
                .get("events")
                .unwrap_or(&value)
                .as_array()
                .ok_or_else(|| Error::Invalid("activity response was not a list".into()))?;
            for activity in values {
                if activities.len() >= 500 {
                    return Ok(activities);
                }
                activities.push(activity.clone());
            }
        }
        Ok(activities)
    }
    pub async fn set_lock(
        &self,
        config: &YaleXsConfig,
        id: &str,
        locked: bool,
    ) -> Result<Value, Error> {
        self.request(
            config,
            Method::PUT,
            &format!(
                "remoteoperate/{}/{}",
                safe_id(id)?,
                if locked { "lock" } else { "unlock" }
            ),
            Some(&json!({})),
        )
        .await
    }
    pub async fn image(&self, device: &DeviceSnapshot) -> Result<reqwest::Response, Error> {
        let url = device
            .raw
            .pointer("/recentImage/secure_url")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Invalid("doorbell image unavailable".into()))?;
        let url = Url::parse(url).map_err(|error| Error::Invalid(error.to_string()))?;
        if url.scheme() != "https" {
            return Err(Error::Invalid("doorbell image URL was not HTTPS".into()));
        }
        status(
            self.http
                .get(url)
                .header(
                    reqwest::header::AUTHORIZATION,
                    device
                        .raw
                        .get("contentToken")
                        .and_then(Value::as_str)
                        .unwrap_or(""),
                )
                .send()
                .await?,
        )
        .await
    }
    async fn request<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        config: &YaleXsConfig,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, Error> {
        self.request_with_version(config, method, path, "0.0.1", body)
            .await
    }
    async fn request_with_version<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        config: &YaleXsConfig,
        method: Method,
        path: &str,
        version: &str,
        body: Option<&B>,
    ) -> Result<T, Error> {
        let url = self
            .root
            .join(path)
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let mut request = self
            .http
            .request(method, url)
            .header("Accept-Version", version)
            .header("x-august-country", "US");
        request = match self.brand {
            Brand::August => request
                .header("x-august-api-key", self.brand.api_key())
                .header("x-august-branding", "august")
                .header("x-august-access-token", &config.access_token),
            Brand::Yale => request
                .header("x-api-key", self.brand.api_key())
                .header("x-branding", "yale")
                .header("x-access-token", &config.access_token),
        };
        if let Some(body) = body {
            request = request.json(body);
        }
        decode(status(request.send().await?).await?).await
    }
}

pub fn address(brand: Brand, id: &str) -> String {
    format!("{}:{id}", brand.id())
}
pub fn activity_event(
    brand: Brand,
    activity: &Value,
    devices: &std::collections::HashMap<String, DeviceSnapshot>,
) -> Option<crate::domain::CameraEvent> {
    use crate::domain::{CameraEvent, CameraEventKind};

    let action = activity.get("action")?.as_str()?;
    let kind = match action {
        "doorbell_motion_detected" => CameraEventKind::Motion,
        "doorbell_call_initiated"
        | "doorbell_call_missed"
        | "doorbell_call_hangup"
        | "lock_accessory_motion_detect"
        | "buttonpush" => CameraEventKind::Doorbell,
        _ => return None,
    };
    let device_id = activity.get("deviceID")?.as_str()?;
    let device = devices
        .get(device_id)
        .filter(|device| device.family == Family::Doorbell)?;
    let started_at = activity_timestamp(activity)?;
    let provider_id = activity
        .pointer("/entities/activity")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| stable_activity_id(activity));
    Some(CameraEvent {
        id: format!("{}:{provider_id}", brand.id()),
        camera_id: Some(address(brand, device_id)),
        camera_name: Some(device.name.clone()),
        kind,
        detections: vec![],
        score: None,
        started_at,
        ended_at: None,
        has_thumbnail: device
            .raw
            .pointer("/recentImage/secure_url")
            .and_then(Value::as_str)
            .is_some(),
        has_clip: false,
        source_type: brand.id().into(),
    })
}
pub fn observations(device: &DeviceSnapshot) -> Vec<ObservedCapability> {
    let mut output = Vec::new();
    match device.family {
        Family::Lock => {
            let status = device
                .raw
                .pointer("/LockStatus/status")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            let locked = match status {
                "locked" | "lock" | "kAugLockState_Locked" | "kAugLockState_SecureMode" => {
                    Some(true)
                }
                "unlocked"
                | "unlock"
                | "unlatched"
                | "kAugLockState_Unlocked"
                | "kAugLockState_Unlatched" => Some(false),
                _ => None,
            };
            if let Some(locked) = locked {
                output.push(observation(
                    CapabilityKind::Lock,
                    CapabilityValue::Boolean(locked),
                    device.writable,
                    vec![],
                ));
            }
            if let Some(door) = device
                .raw
                .pointer("/LockStatus/doorState")
                .and_then(Value::as_str)
            {
                output.push(observation(
                    CapabilityKind::Contact,
                    CapabilityValue::Boolean(matches!(
                        door,
                        "open" | "kAugLockDoorState_Open" | "kAugDoorState_Open"
                    )),
                    false,
                    vec![],
                ));
            }
            if let Some(battery) = device.raw.get("battery").and_then(Value::as_f64) {
                output.push(number(
                    CapabilityKind::Battery,
                    if battery <= 1.0 {
                        battery * 100.0
                    } else {
                        battery
                    },
                    "%",
                ));
            }
            output.push(observation(
                CapabilityKind::Connectivity,
                CapabilityValue::Boolean(online(&device.raw)),
                false,
                vec![],
            ));
        }
        Family::Keypad => {
            output.push(observation(
                CapabilityKind::Connectivity,
                CapabilityValue::Boolean(true),
                false,
                vec![],
            ));
            if let Some(battery) = device
                .raw
                .get("batteryLevel")
                .or_else(|| device.raw.get("battery"))
                .and_then(Value::as_f64)
            {
                output.push(number(CapabilityKind::Battery, battery, "%"));
            }
        }
        Family::Doorbell => {
            output.push(observation(
                CapabilityKind::Connectivity,
                CapabilityValue::Boolean(matches!(
                    device.raw.get("status").and_then(Value::as_str),
                    Some("doorbell_call_status_online" | "standby")
                )),
                false,
                vec![],
            ));
            if let Some(battery) = device
                .raw
                .pointer("/telemetry/battery_soc")
                .and_then(Value::as_f64)
            {
                output.push(number(CapabilityKind::Battery, battery, "%"));
            }
            if device
                .raw
                .pointer("/recentImage/secure_url")
                .and_then(Value::as_str)
                .is_some()
            {
                output.push(observation(
                    CapabilityKind::Snapshot,
                    CapabilityValue::Text("available".into()),
                    false,
                    vec![],
                ));
            }
        }
    }
    output
}
fn online(raw: &Value) -> bool {
    raw.pointer("/Bridge/status/current")
        .and_then(Value::as_str)
        .is_some_and(|v| v.eq_ignore_ascii_case("online"))
        || raw
            .pointer("/Bridge/operative")
            .and_then(Value::as_bool)
            .unwrap_or(false)
}
fn observation(
    kind: CapabilityKind,
    value: CapabilityValue,
    writable: bool,
    options: Vec<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value,
        unit: None,
        writable,
        options,
    }
}
fn number(kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
        writable: false,
        options: vec![],
    }
}
fn entries(value: &Value) -> impl Iterator<Item = (&str, &Value)> {
    value
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.as_str(), value))
}
fn house_ids(value: &Value) -> Vec<String> {
    if let Some(object) = value.as_object() {
        return object.keys().cloned().collect();
    }
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|house| {
            house
                .get("HouseID")
                .or_else(|| house.get("houseID"))
                .or_else(|| house.get("id"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect()
}
fn stable_activity_id(value: &Value) -> String {
    value
        .to_string()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            hash.wrapping_mul(0x100_0000_01b3) ^ byte as u64
        })
        .to_string()
}
fn safe_id(value: &str) -> Result<&str, Error> {
    (!value.is_empty()
        && value.len() <= 160
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
    .then_some(value)
    .ok_or_else(|| Error::Invalid("invalid device ID".into()))
}
async fn status(response: reqwest::Response) -> Result<reqwest::Response, Error> {
    match response.status() {
        s if s.is_success() => Ok(response),
        StatusCode::UNAUTHORIZED => Err(Error::Authentication),
        StatusCode::FORBIDDEN => Err(Error::Forbidden),
        StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
        s => Err(Error::Http(s)),
    }
}
async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, Error> {
    if response
        .content_length()
        .is_some_and(|v| v as usize > MAX_BYTES)
    {
        return Err(Error::Invalid("response too large".into()));
    }
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_BYTES {
        return Err(Error::Invalid("response too large".into()));
    }
    serde_json::from_slice(&bytes).map_err(|e| Error::Invalid(e.to_string()))
}

pub fn activity_timestamp(value: &Value) -> Option<DateTime<Utc>> {
    value
        .get("dateTime")
        .and_then(Value::as_f64)
        .and_then(|ms| DateTime::from_timestamp_millis(ms as i64))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_read_only_shared_lock() {
        let device = DeviceSnapshot {
            id: "1".into(),
            name: "Door".into(),
            model: None,
            family: Family::Lock,
            writable: false,
            raw: json!({"LockStatus":{"status":"locked","doorState":"open"},"battery":0.8}),
        };
        let values = observations(&device);
        assert!(
            values
                .iter()
                .any(|v| v.kind == CapabilityKind::Lock && !v.writable)
        );
        assert!(values.iter().any(|v| v.kind == CapabilityKind::Contact));
    }

    #[test]
    fn maps_stable_doorbell_activity() {
        let devices = [DeviceSnapshot {
            id: "doorbell-1".into(),
            name: "Front Door".into(),
            model: Some("doorbell".into()),
            family: Family::Doorbell,
            writable: false,
            raw: json!({"recentImage":{"secure_url":"https://images.example/latest.jpg"}}),
        }]
        .into_iter()
        .map(|device| (device.id.clone(), device))
        .collect();
        let raw = json!({
            "entities":{"activity":"event-1"},
            "deviceID":"doorbell-1",
            "action":"doorbell_motion_detected",
            "dateTime":1786752000000_i64
        });

        let event = activity_event(Brand::Yale, &raw, &devices).expect("motion event");

        assert_eq!(event.id, "yale:event-1");
        assert_eq!(event.camera_id.as_deref(), Some("yale:doorbell-1"));
        assert_eq!(event.kind, crate::domain::CameraEventKind::Motion);
        assert!(event.has_thumbnail);
    }

    #[test]
    fn ignores_non_camera_activity() {
        let raw = json!({
            "deviceID":"lock-1",
            "action":"remote_unlock",
            "dateTime":1786752000000_i64
        });
        assert!(activity_event(Brand::August, &raw, &Default::default()).is_none());
    }
}

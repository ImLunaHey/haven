use std::time::Duration;

use chrono::Utc;
use reqwest::{StatusCode, Url};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use thiserror::Error;

use crate::config::NetatmoConfig;

use super::mapping::{DeviceFamily, DeviceSnapshot};

const API_ROOT: &str = "https://api.netatmo.com/";
const AUTHORIZE_URL: &str = "https://api.netatmo.com/oauth2/authorize";
const TOKEN_URL: &str = "https://api.netatmo.com/oauth2/token";
const MAX_BYTES: usize = 8 * 1_048_576;
const MAX_DEVICES: usize = 1_000;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Netatmo credentials were rejected")]
    Authentication,
    #[error("Netatmo permission is insufficient")]
    Forbidden,
    #[error("Netatmo rate limit was reached")]
    RateLimited,
    #[error("Netatmo returned HTTP {0}")]
    Http(StatusCode),
    #[error("Netatmo request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Netatmo returned invalid data: {0}")]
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
pub struct Inventory {
    pub devices: Vec<DeviceSnapshot>,
    pub events: Vec<Value>,
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    root: Url,
}

impl Client {
    pub fn new(timeout_seconds: u64) -> Result<Self, Error> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(timeout_seconds))
                .user_agent(concat!("Haven/", env!("CARGO_PKG_VERSION")))
                .build()?,
            root: Url::parse(API_ROOT).map_err(|error| Error::Invalid(error.to_string()))?,
        })
    }

    pub fn authorization_url(&self, config: &NetatmoConfig, state: &str) -> Result<Url, Error> {
        let mut url =
            Url::parse(AUTHORIZE_URL).map_err(|error| Error::Invalid(error.to_string()))?;
        url.query_pairs_mut()
            .append_pair("client_id", &config.client_id)
            .append_pair("redirect_uri", &config.redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", &config.scopes)
            .append_pair("state", state);
        Ok(url)
    }

    pub async fn exchange(&self, config: &NetatmoConfig, code: &str) -> Result<Token, Error> {
        self.token(
            config,
            &[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", &config.redirect_uri),
            ],
        )
        .await
    }

    pub async fn refresh(&self, config: &NetatmoConfig) -> Result<Token, Error> {
        self.token(
            config,
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &config.refresh_token),
            ],
        )
        .await
    }

    async fn token(&self, config: &NetatmoConfig, fields: &[(&str, &str)]) -> Result<Token, Error> {
        let mut form = fields.to_vec();
        form.push(("client_id", &config.client_id));
        form.push(("client_secret", &config.client_secret));
        decode(status(self.http.post(TOKEN_URL).form(&form).send().await?).await?).await
    }

    pub async fn inventory(&self, config: &NetatmoConfig) -> Result<Inventory, Error> {
        let topology = self.api(config, "api/homesdata", &[]).await?;
        let homes = topology
            .pointer("/body/homes")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::Invalid("homesdata did not contain homes".into()))?;
        let mut devices = Vec::new();
        let mut events = Vec::new();
        for home in homes.iter().take(100) {
            let Some(home_id) = home.get("id").and_then(Value::as_str) else {
                continue;
            };
            let status = match self
                .api(config, "api/homestatus", &[("home_id", home_id)])
                .await
            {
                Ok(value) => Some(value),
                Err(error @ (Error::Authentication | Error::RateLimited)) => return Err(error),
                Err(error) => {
                    tracing::warn!(%error, home_id, "Netatmo home status failed; retaining topology data");
                    None
                }
            };
            let status_home = status
                .as_ref()
                .and_then(|value| value.pointer("/body/home"));
            collect_home(home, status_home, &mut devices)?;
            match self
                .api(config, "api/getevents", &[("home_id", home_id)])
                .await
            {
                Ok(value) => {
                    if let Some(values) =
                        value.pointer("/body/home/events").and_then(Value::as_array)
                    {
                        events.extend(values.iter().take(500 - events.len()).cloned());
                    }
                }
                Err(error @ (Error::Authentication | Error::RateLimited)) => return Err(error),
                Err(error) => {
                    tracing::warn!(%error, home_id, "Netatmo event history failed; retaining earlier events")
                }
            }
        }
        for (endpoint, family) in [
            ("api/getstationsdata", DeviceFamily::Weather),
            ("api/gethomecoachsdata", DeviceFamily::Aircare),
        ] {
            match self.api(config, endpoint, &[]).await {
                Ok(value) => collect_account_devices(&value, family, &mut devices)?,
                Err(Error::Forbidden | Error::Http(StatusCode::NOT_FOUND)) => {}
                Err(error @ (Error::Authentication | Error::RateLimited)) => return Err(error),
                Err(error) => {
                    tracing::warn!(%error, endpoint, "optional Netatmo product inventory failed")
                }
            }
        }
        Ok(Inventory { devices, events })
    }

    pub async fn set_room(
        &self,
        config: &NetatmoConfig,
        home_id: &str,
        room_id: &str,
        mode: &str,
        temperature: Option<f64>,
    ) -> Result<(), Error> {
        let mut fields = vec![
            ("home_id".to_owned(), home_id.to_owned()),
            ("room_id".to_owned(), room_id.to_owned()),
            ("mode".to_owned(), mode.to_owned()),
        ];
        if let Some(value) = temperature {
            fields.push(("temp".to_owned(), value.to_string()));
        }
        self.api_owned(config, "api/setroomthermpoint", &fields)
            .await
            .map(|_| ())
    }

    pub async fn register_webhook(&self, config: &NetatmoConfig) -> Result<(), Error> {
        if config.webhook_url.is_empty() {
            return Ok(());
        }
        self.api(config, "api/addwebhook", &[("url", &config.webhook_url)])
            .await
            .map(|_| ())
    }

    pub async fn drop_webhook(&self, config: &NetatmoConfig) -> Result<(), Error> {
        self.api(config, "api/dropwebhook", &[]).await.map(|_| ())
    }

    pub async fn set_home_mode(
        &self,
        config: &NetatmoConfig,
        home_id: &str,
        mode: &str,
    ) -> Result<(), Error> {
        self.api(
            config,
            "api/setthermmode",
            &[("home_id", home_id), ("mode", mode)],
        )
        .await
        .map(|_| ())
    }

    pub async fn set_module_value(
        &self,
        config: &NetatmoConfig,
        home_id: &str,
        module_id: &str,
        key: &str,
        value: Value,
    ) -> Result<(), Error> {
        if !matches!(key, "floodlight" | "monitoring" | "on" | "brightness") {
            return Err(Error::Invalid("unsupported module command".into()));
        }
        let mut module = Map::new();
        module.insert("id".into(), Value::String(module_id.into()));
        module.insert(key.into(), value);
        let payload = json!({"home":{"id":home_id,"modules":[Value::Object(module)]}});
        let url = self
            .root
            .join("api/setstate")
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let response = self
            .http
            .post(url)
            .bearer_auth(&config.access_token)
            .json(&payload)
            .send()
            .await?;
        let value: Value = decode(status(response).await?).await?;
        ensure_api_ok(&value)
    }

    pub async fn snapshot(
        &self,
        config: &NetatmoConfig,
        device: &DeviceSnapshot,
    ) -> Result<reqwest::Response, Error> {
        let base = device
            .raw
            .get("vpn_url")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Invalid("camera snapshot URL unavailable".into()))?;
        let base = Url::parse(base).map_err(|error| Error::Invalid(error.to_string()))?;
        if base.scheme() != "https" || base.host_str().is_none() {
            return Err(Error::Invalid("camera snapshot URL was invalid".into()));
        }
        let url = base
            .join("/live/snapshot_720.jpg")
            .map_err(|error| Error::Invalid(error.to_string()))?;
        status(
            self.http
                .get(url)
                .bearer_auth(&config.access_token)
                .send()
                .await?,
        )
        .await
    }

    async fn api(
        &self,
        config: &NetatmoConfig,
        endpoint: &str,
        fields: &[(&str, &str)],
    ) -> Result<Value, Error> {
        let owned = fields
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect::<Vec<_>>();
        self.api_owned(config, endpoint, &owned).await
    }

    async fn api_owned(
        &self,
        config: &NetatmoConfig,
        endpoint: &str,
        fields: &[(String, String)],
    ) -> Result<Value, Error> {
        let url = self
            .root
            .join(endpoint)
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let response = self
            .http
            .post(url)
            .bearer_auth(&config.access_token)
            .form(fields)
            .send()
            .await?;
        let value: Value = decode(status(response).await?).await?;
        ensure_api_ok(&value)?;
        Ok(value)
    }
}

fn collect_home(
    home: &Value,
    status: Option<&Value>,
    output: &mut Vec<DeviceSnapshot>,
) -> Result<(), Error> {
    let home_id = home.get("id").and_then(Value::as_str).unwrap_or_default();
    push_device(
        output,
        snapshot(home, status, DeviceFamily::Home, Some(home_id)),
    )?;
    for (key, family) in [
        ("rooms", DeviceFamily::Room),
        ("modules", DeviceFamily::Module),
    ] {
        let status_values = status
            .and_then(|value| value.get(key))
            .and_then(Value::as_array);
        for raw in home
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(id) = raw.get("id").and_then(Value::as_str) else {
                continue;
            };
            let status_raw = status_values.and_then(|values| {
                values
                    .iter()
                    .find(|value| value.get("id").and_then(Value::as_str) == Some(id))
            });
            push_device(output, snapshot(raw, status_raw, family, Some(home_id)))?;
        }
    }
    Ok(())
}

fn collect_account_devices(
    value: &Value,
    family: DeviceFamily,
    output: &mut Vec<DeviceSnapshot>,
) -> Result<(), Error> {
    for raw in value
        .pointer("/body/devices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        push_device(output, snapshot(raw, None, family, None))?;
        for module in raw
            .get("modules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            push_device(output, snapshot(module, None, family, None))?;
        }
    }
    Ok(())
}

fn snapshot(
    raw: &Value,
    status: Option<&Value>,
    family: DeviceFamily,
    home_id: Option<&str>,
) -> DeviceSnapshot {
    let mut merged = raw.clone();
    if let (Some(target), Some(source)) =
        (merged.as_object_mut(), status.and_then(Value::as_object))
    {
        merge(target, source);
    }
    let id = merged
        .get("id")
        .or_else(|| merged.get("_id"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let name = merged
        .get("name")
        .or_else(|| merged.get("module_name"))
        .or_else(|| merged.get("station_name"))
        .and_then(Value::as_str)
        .unwrap_or("Netatmo device")
        .to_owned();
    let model = merged
        .get("type")
        .and_then(Value::as_str)
        .map(str::to_owned);
    DeviceSnapshot {
        id,
        name,
        model,
        home_id: home_id.map(str::to_owned),
        family,
        raw: merged,
    }
}

fn merge(target: &mut Map<String, Value>, source: &Map<String, Value>) {
    for (key, value) in source {
        target.insert(key.clone(), value.clone());
    }
}

fn push_device(output: &mut Vec<DeviceSnapshot>, device: DeviceSnapshot) -> Result<(), Error> {
    if device.id.is_empty() {
        return Ok(());
    }
    if output.len() >= MAX_DEVICES {
        return Err(Error::Invalid("device inventory too large".into()));
    }
    if let Some(existing) = output
        .iter_mut()
        .find(|candidate| candidate.id == device.id)
    {
        *existing = device;
    } else {
        output.push(device);
    }
    Ok(())
}

fn ensure_api_ok(value: &Value) -> Result<(), Error> {
    if value
        .get("status")
        .and_then(Value::as_str)
        .is_some_and(|status| status != "ok")
        || value.get("error").is_some()
    {
        return Err(Error::Invalid("provider reported an API error".into()));
    }
    Ok(())
}

async fn status(response: reqwest::Response) -> Result<reqwest::Response, Error> {
    match response.status() {
        status if status.is_success() => Ok(response),
        StatusCode::UNAUTHORIZED => Err(Error::Authentication),
        StatusCode::FORBIDDEN => Err(Error::Forbidden),
        StatusCode::TOO_MANY_REQUESTS => Err(Error::RateLimited),
        status => Err(Error::Http(status)),
    }
}

async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, Error> {
    if response
        .content_length()
        .is_some_and(|length| length as usize > MAX_BYTES)
    {
        return Err(Error::Invalid("response too large".into()));
    }
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_BYTES {
        return Err(Error::Invalid("response too large".into()));
    }
    serde_json::from_slice(&bytes).map_err(|error| Error::Invalid(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_status_overlays_topology_without_losing_identity() {
        let home = json!({
            "id": "home-1",
            "name": "Home",
            "rooms": [{"id":"room-1","name":"Kitchen"}],
            "modules": [{"id":"module-1","name":"Thermostat","type":"NATherm1"}]
        });
        let status = json!({
            "rooms": [{"id":"room-1","therm_measured_temperature":20.5}],
            "modules": [{"id":"module-1","reachable":true}]
        });
        let mut devices = Vec::new();

        collect_home(&home, Some(&status), &mut devices).expect("valid inventory");

        assert_eq!(devices.len(), 3);
        let room = devices
            .iter()
            .find(|device| device.id == "room-1")
            .expect("room");
        assert_eq!(room.home_id.as_deref(), Some("home-1"));
        assert_eq!(
            room.raw
                .get("therm_measured_temperature")
                .and_then(Value::as_f64),
            Some(20.5)
        );
        let module = devices
            .iter()
            .find(|device| device.id == "module-1")
            .expect("module");
        assert_eq!(module.model.as_deref(), Some("NATherm1"));
        assert_eq!(
            module.raw.get("reachable").and_then(Value::as_bool),
            Some(true)
        );
    }

    #[test]
    fn provider_error_envelopes_are_rejected() {
        assert!(ensure_api_ok(&json!({"status":"ok","body":{}})).is_ok());
        assert!(ensure_api_ok(&json!({"status":"error"})).is_err());
        assert!(ensure_api_ok(&json!({"error":{"code":3}})).is_err());
    }
}

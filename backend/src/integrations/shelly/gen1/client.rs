use super::{commands, components};
use crate::{
    config::{ShellyConfig, ShellyDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
    integrations::shelly::{ComponentBatch, DeviceInfo},
};
use anyhow::{Context, Result, ensure};
use reqwest::{Client, StatusCode, Url};
use serde_json::Value;

const MAX_RESPONSE_BYTES: usize = 2 * 1_048_576;

#[derive(Clone)]
pub(in crate::integrations::shelly) struct Gen1Client {
    client: Client,
    base_url: Url,
    password: String,
}

impl Gen1Client {
    pub(in crate::integrations::shelly) fn new(
        device: &ShellyDeviceConfig,
        config: &ShellyConfig,
    ) -> Result<Self> {
        let client = Client::builder()
            .danger_accept_invalid_certs(!device.verify_tls)
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .user_agent("Haven Shelly integration")
            .build()
            .context("could not create Shelly Gen1 HTTP client")?;
        let mut base_url = Url::parse(&device.base_url).context("invalid Shelly URL")?;
        base_url.set_path("/");
        Ok(Self {
            client,
            base_url,
            password: device.password.clone(),
        })
    }

    pub(in crate::integrations::shelly) async fn device_info(&self) -> Result<DeviceInfo> {
        let value = self.request("shelly", &[]).await?;
        let generation = value.get("gen").and_then(Value::as_u64).unwrap_or(1);
        let generation = u8::try_from(generation).context("invalid Shelly generation")?;
        let id = string_field(&value, &["id", "mac", "type"])
            .context("Shelly identity response had no id")?;
        let model = string_field(&value, &["model", "type", "app"])
            .context("Shelly identity response had no model")?;
        Ok(DeviceInfo {
            id,
            model: model.clone(),
            r#gen: generation,
            app: string_field(&value, &["app", "type"]).unwrap_or(model),
            ver: string_field(&value, &["ver", "fw", "fw_id"]).unwrap_or_default(),
            auth_en: value
                .get("auth_en")
                .or_else(|| value.get("auth"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
        })
    }

    pub(in crate::integrations::shelly) async fn observe(
        &self,
        configured: &ShellyDeviceConfig,
    ) -> Result<(DeviceInfo, Vec<ComponentBatch>)> {
        let info = self.device_info().await?;
        ensure!(
            info.r#gen == 1,
            "Shelly Gen{} is not a Gen1 device",
            info.r#gen
        );
        let (status, settings) =
            tokio::try_join!(self.request("status", &[]), self.request("settings", &[]))?;
        Ok((
            info,
            components::map(&configured.id, &configured.name, &status, &settings),
        ))
    }

    pub(in crate::integrations::shelly) async fn command(
        &self,
        component: &str,
        kind: &CapabilityKind,
        value: &CapabilityValue,
    ) -> Result<()> {
        commands::execute(self, component, kind, value).await
    }

    pub(super) async fn request(&self, path: &str, query: &[(String, String)]) -> Result<Value> {
        let url = self
            .base_url
            .join(path)
            .context("invalid Shelly Gen1 path")?;
        let mut request = self.client.get(url).query(query);
        if !self.password.is_empty() {
            request = request.basic_auth("admin", Some(&self.password));
        }
        let response = request.send().await.context("Shelly Gen1 request failed")?;
        if response.status() == StatusCode::UNAUTHORIZED && self.password.is_empty() {
            anyhow::bail!("Shelly device requires a password");
        }
        let status = response.status();
        ensure!(status.is_success(), "Shelly Gen1 returned HTTP {status}");
        ensure!(
            response
                .content_length()
                .is_none_or(|size| size <= MAX_RESPONSE_BYTES as u64),
            "Shelly Gen1 response exceeded two MiB"
        );
        let bytes = response
            .bytes()
            .await
            .context("could not read Shelly Gen1 response")?;
        ensure!(
            bytes.len() <= MAX_RESPONSE_BYTES,
            "Shelly Gen1 response exceeded two MiB"
        );
        serde_json::from_slice(&bytes).context("invalid Shelly Gen1 JSON response")
    }
}

fn string_field(value: &Value, fields: &[&str]) -> Option<String> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(Value::as_str))
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn server(responses: Vec<&'static str>) -> (String, tokio::task::JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let task = tokio::spawn(async move {
            for body in responses {
                let (mut stream, _) = listener.accept().await.expect("accept");
                let mut request = vec![0; 4096];
                let _ = stream.read(&mut request).await.expect("request");
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream
                    .write_all(response.as_bytes())
                    .await
                    .expect("response");
            }
        });
        (format!("http://{address}"), task)
    }

    #[tokio::test]
    async fn detects_gen1_and_reads_authoritative_state() {
        let (base_url, task) = server(vec![
            r#"{"type":"SHSW-PM","mac":"AABBCCDDEEFF","auth":false,"fw":"20230913/v1.14.0"}"#,
            r#"{"type":"SHSW-PM","mac":"AABBCCDDEEFF","auth":false,"fw":"20230913/v1.14.0"}"#,
            r#"{"relays":[{"ison":true}],"meters":[{"power":17.5,"total":420.0}],"uptime":12}"#,
            r#"{"relays":[{"name":"Coffee machine"}]}"#,
        ])
        .await;
        let device = ShellyDeviceConfig {
            id: "kitchen".into(),
            name: "Kitchen Shelly".into(),
            base_url,
            verify_tls: true,
            ..ShellyDeviceConfig::default()
        };
        let client = Gen1Client::new(&device, &ShellyConfig::default()).expect("client");
        assert_eq!(client.device_info().await.expect("identity").r#gen, 1);
        let (info, batches) = client.observe(&device).await.expect("observation");
        assert_eq!(info.model, "SHSW-PM");
        assert!(
            batches
                .iter()
                .any(|batch| batch.name.ends_with("Coffee machine"))
        );
        task.await.expect("server");
    }
}

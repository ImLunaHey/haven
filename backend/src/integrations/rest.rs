use crate::{
    config::{RestCapabilityConfig, RestResourceConfig, RestValueType},
    domain::CapabilityValue,
    integrations::ObservedCapability,
};
use anyhow::{Context, Result, bail, ensure};
use reqwest::{Client, Method, RequestBuilder};

const MAX_RESPONSE_BYTES: usize = 1_048_576;

pub fn address(id: &str) -> String {
    format!("rest:{id}")
}

fn client(resource: &RestResourceConfig, timeout_seconds: u64) -> Result<Client> {
    Client::builder()
        .danger_accept_invalid_certs(!resource.verify_tls)
        .timeout(std::time::Duration::from_secs(timeout_seconds))
        .user_agent("Haven REST integration")
        .build()
        .context("could not create REST client")
}

fn authenticate(request: RequestBuilder, resource: &RestResourceConfig) -> RequestBuilder {
    let request = resource
        .headers
        .iter()
        .fold(request, |request, (name, value)| {
            request.header(name, value)
        });
    if !resource.bearer_token.is_empty() {
        request.bearer_auth(&resource.bearer_token)
    } else if !resource.username.is_empty() {
        request.basic_auth(&resource.username, Some(&resource.password))
    } else {
        request
    }
}

fn extract_value(
    document: &serde_json::Value,
    capability: &RestCapabilityConfig,
) -> Result<CapabilityValue> {
    let value = if capability.json_pointer.is_empty() {
        document
    } else {
        document
            .pointer(&capability.json_pointer)
            .with_context(|| format!("JSON Pointer {} was not present", capability.json_pointer))?
    };
    let value = match capability.value_type {
        RestValueType::Number => CapabilityValue::Number(
            value
                .as_f64()
                .filter(|value| value.is_finite())
                .context("REST value was not a finite number")?,
        ),
        RestValueType::Boolean => {
            CapabilityValue::Boolean(value.as_bool().context("REST value was not a boolean")?)
        }
        RestValueType::Text => CapabilityValue::Text(
            value
                .as_str()
                .context("REST value was not text")?
                .to_owned(),
        ),
        RestValueType::TextList => CapabilityValue::TextList(
            value
                .as_array()
                .context("REST value was not an array")?
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .context("REST text list contained a non-text value")
                })
                .collect::<Result<Vec<_>>>()?,
        ),
    };
    if let CapabilityValue::Text(text) = &value
        && !capability.options.is_empty()
    {
        ensure!(
            capability.options.contains(text),
            "REST text value was not one of the configured options"
        );
    }
    Ok(value)
}

pub async fn poll(
    resource: &RestResourceConfig,
    timeout_seconds: u64,
) -> Result<Vec<ObservedCapability>> {
    let response = authenticate(
        client(resource, timeout_seconds)?.get(&resource.url),
        resource,
    )
    .send()
    .await
    .context("REST poll failed")?
    .error_for_status()
    .context("REST resource returned an error response")?;
    ensure!(
        response
            .content_length()
            .is_none_or(|length| length <= MAX_RESPONSE_BYTES as u64),
        "REST response exceeded one MiB"
    );
    let bytes = response
        .bytes()
        .await
        .context("could not read REST response")?;
    ensure!(
        bytes.len() <= MAX_RESPONSE_BYTES,
        "REST response exceeded one MiB"
    );
    let document: serde_json::Value =
        serde_json::from_slice(&bytes).context("REST response was not valid JSON")?;
    resource
        .capabilities
        .iter()
        .map(|capability| {
            Ok(ObservedCapability {
                name: None,
                kind: capability.kind.clone(),
                value: extract_value(&document, capability)?,
                unit: capability.unit.clone(),
                writable: capability.command.is_some(),
                options: capability.options.clone(),
            })
        })
        .collect()
}

pub async fn command(
    resource: &RestResourceConfig,
    capability_kind: &crate::domain::CapabilityKind,
    value: &CapabilityValue,
    timeout_seconds: u64,
) -> Result<()> {
    let capability = resource
        .capabilities
        .iter()
        .find(|capability| capability.kind == *capability_kind)
        .context("REST capability is not configured")?;
    let command = capability
        .command
        .as_ref()
        .context("REST capability is read-only")?;
    let method = Method::from_bytes(command.method.as_bytes()).context("invalid REST method")?;
    if !matches!(method, Method::POST | Method::PUT | Method::PATCH) {
        bail!("REST command method is not allowed");
    }
    let request = client(resource, timeout_seconds)?.request(method, &command.url);
    let request = authenticate(request, resource);
    let request = command
        .headers
        .iter()
        .fold(request, |request, (name, value)| {
            request.header(name, value)
        });
    let payload = match &command.value_field {
        Some(field) => serde_json::json!({ field: value }),
        None => serde_json::to_value(value).context("could not encode REST command value")?,
    };
    request
        .json(&payload)
        .send()
        .await
        .context("REST command failed")?
        .error_for_status()
        .context("REST command returned an error response")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::RestCommandConfig, domain::CapabilityKind};
    use std::collections::HashMap;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    fn resource(url: String) -> RestResourceConfig {
        RestResourceConfig {
            id: "air".into(),
            name: "Air monitor".into(),
            url,
            capabilities: vec![RestCapabilityConfig {
                kind: CapabilityKind::Temperature,
                json_pointer: "/climate/temperature".into(),
                value_type: RestValueType::Number,
                unit: Some("°C".into()),
                options: vec![],
                command: None,
            }],
            ..RestResourceConfig::default()
        }
    }

    #[test]
    fn extracts_strongly_typed_json_pointer_values() {
        let document = serde_json::json!({"climate":{"temperature":22.4}});
        let capability = &resource("http://localhost".into()).capabilities[0].clone();
        assert_eq!(
            extract_value(&document, capability).expect("typed value"),
            CapabilityValue::Number(22.4)
        );
    }

    #[tokio::test]
    async fn polls_json_and_sends_structured_commands() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind REST test");
        let address = listener.local_addr().expect("REST test address");
        let server = tokio::spawn(async move {
            for index in 0..2 {
                let (mut stream, _) = listener.accept().await.expect("REST request");
                let mut bytes = vec![0; 4096];
                let length = stream.read(&mut bytes).await.expect("read REST request");
                let request = String::from_utf8_lossy(&bytes[..length]);
                if index == 0 {
                    assert!(request.starts_with("GET /state "));
                    stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 32\r\nConnection: close\r\n\r\n{\"climate\":{\"temperature\":22.4}}")
                        .await.expect("write REST state");
                } else {
                    assert!(request.starts_with("PUT /target "));
                    assert!(request.contains("{\"value\":23.0}"));
                    stream
                        .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
                        .await
                        .expect("write REST command response");
                }
            }
        });
        let mut target = resource(format!("http://{address}/state"));
        target.capabilities[0].command = Some(RestCommandConfig {
            url: format!("http://{address}/target"),
            method: "PUT".into(),
            value_field: Some("value".into()),
            headers: HashMap::new(),
        });
        let observations = poll(&target, 2).await.expect("poll REST state");
        assert_eq!(observations[0].value, CapabilityValue::Number(22.4));
        assert!(observations[0].writable);
        command(
            &target,
            &CapabilityKind::Temperature,
            &CapabilityValue::Number(23.0),
            2,
        )
        .await
        .expect("send REST command");
        server.await.expect("REST server");
    }
}

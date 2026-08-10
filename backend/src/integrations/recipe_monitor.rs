use anyhow::{Context, Result, bail};
use reqwest::{Client, RequestBuilder, Url};
use serde_json::Value;

use crate::{
    config::RecipeTargetConfig,
    domain::CapabilityValue,
    integration_recipes::{self, AuthRecipe, FieldRecipe, FieldValue, HttpMethod},
    integrations::ObservedCapability,
};

const MAX_RESPONSE_BYTES: usize = 1_048_576;

#[derive(Debug, Clone)]
pub struct RecipeSample {
    pub protocol: String,
    pub manufacturer: String,
    pub model: String,
    pub observations: Vec<ObservedCapability>,
}

pub async fn poll(client: &Client, target: &RecipeTargetConfig) -> Result<RecipeSample> {
    let recipe = integration_recipes::find(target.domain.trim())
        .with_context(|| format!("unknown integration recipe '{}'", target.domain))?;
    let initial_request = request(client, target, recipe)?;
    let mut response = initial_request
        .send()
        .await
        .with_context(|| format!("{} request failed", recipe.domain))?;
    if recipe.domain == "transmission"
        && response.status() == reqwest::StatusCode::CONFLICT
        && let Some(session) = response.headers().get("X-Transmission-Session-Id").cloned()
    {
        response = request(client, target, recipe)?
            .header("X-Transmission-Session-Id", session)
            .send()
            .await
            .context("Transmission session retry failed")?;
    }
    let response = response
        .error_for_status()
        .with_context(|| format!("{} returned an error response", recipe.domain))?;
    let bytes = response.bytes().await.context("could not read response")?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        bail!("integration response exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    let payload: Value = serde_json::from_slice(&bytes).context("invalid JSON response")?;
    let mut observations = vec![ObservedCapability {
        kind: crate::domain::CapabilityKind::Connectivity,
        value: CapabilityValue::Boolean(true),
        unit: None,
        writable: false,
        options: Vec::new(),
    }];
    observations.extend(
        recipe
            .fields
            .iter()
            .filter_map(|field| extract(field, &payload)),
    );
    Ok(RecipeSample {
        protocol: recipe.domain.clone(),
        manufacturer: recipe.manufacturer.clone(),
        model: recipe.model.clone(),
        observations,
    })
}

fn request(
    client: &Client,
    target: &RecipeTargetConfig,
    recipe: &integration_recipes::IntegrationRecipe,
) -> Result<RequestBuilder> {
    let mut url = endpoint(&target.base_url, &recipe.path)?;
    if let AuthRecipe::Query { name } = &recipe.auth {
        url.query_pairs_mut().append_pair(name, target.token.trim());
    }
    let mut request = match recipe.method {
        HttpMethod::Get => client.get(url),
        HttpMethod::Post => client.post(url),
    };
    request = match &recipe.auth {
        AuthRecipe::None | AuthRecipe::Query { .. } => request,
        AuthRecipe::Bearer => request.bearer_auth(target.token.trim()),
        AuthRecipe::Basic => {
            request.basic_auth(target.username.trim(), Some(target.password.trim()))
        }
        AuthRecipe::Header { name } => request.header(name, target.token.trim()),
    };
    if let Some(body) = &recipe.body {
        request = request.json(body);
    }
    Ok(request.header("User-Agent", "Haven/0.1 home-automation"))
}

fn endpoint(base_url: &str, suffix: &str) -> Result<Url> {
    let mut url = Url::parse(base_url.trim()).context("invalid integration URL")?;
    if suffix.is_empty() {
        return Ok(url);
    }
    let mut path = url
        .path_segments_mut()
        .map_err(|()| anyhow::anyhow!("integration URL cannot be a base URL"))?;
    path.pop_if_empty();
    for segment in suffix.trim_start_matches('/').split('/') {
        path.push(segment);
    }
    drop(path);
    Ok(url)
}

fn extract(field: &FieldRecipe, payload: &Value) -> Option<ObservedCapability> {
    let value = field
        .pointers
        .iter()
        .find_map(|pointer| payload.pointer(pointer))?;
    let value = match field.value {
        FieldValue::Number => CapabilityValue::Number(json_number(value)?),
        FieldValue::Boolean => CapabilityValue::Boolean(json_boolean(value)?),
        FieldValue::Text => CapabilityValue::Text(json_text(value)?),
        FieldValue::Count => CapabilityValue::Number(match value {
            Value::Array(values) => values.len() as f64,
            Value::Object(values) => values.len() as f64,
            _ => json_number(value)?,
        }),
    };
    Some(ObservedCapability {
        kind: field.capability.clone(),
        value,
        unit: field.unit.clone(),
        writable: false,
        options: Vec::new(),
    })
}

fn json_number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str()?.replace(',', "").parse().ok())
        .filter(|value| value.is_finite())
}

fn json_boolean(value: &Value) -> Option<bool> {
    value.as_bool().or_else(|| match value.as_str()? {
        "true" | "on" | "online" | "ok" | "up" | "running" => Some(true),
        "false" | "off" | "offline" | "down" | "stopped" => Some(false),
        _ => None,
    })
}

fn json_text(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.chars().take(256).collect()),
        Value::Number(value) => Some(value.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> RecipeTargetConfig {
        RecipeTargetConfig {
            id: "service".into(),
            name: "Service".into(),
            domain: "transmission".into(),
            base_url: "https://service.example.test".into(),
            token: "token".into(),
            username: "haven".into(),
            password: "secret".into(),
        }
    }

    #[test]
    fn extracts_typed_values_from_fallback_pointers() {
        let field = FieldRecipe {
            pointers: vec!["/missing".into(), "/value".into()],
            capability: crate::domain::CapabilityKind::Count,
            value: FieldValue::Number,
            unit: None,
        };
        let observed = extract(&field, &serde_json::json!({"value":"42"})).unwrap();
        assert_eq!(observed.value, CapabilityValue::Number(42.0));
    }

    #[test]
    fn request_uses_compiled_method_path_and_authentication() {
        let recipe = integration_recipes::find("transmission").unwrap();
        let request = request(&Client::new(), &target(), recipe)
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(request.method(), reqwest::Method::POST);
        assert_eq!(request.url().path(), "/transmission/rpc");
        assert!(request.headers().contains_key("authorization"));
    }

    #[tokio::test]
    async fn transmission_session_challenge_is_retried() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut first, _) = listener.accept().await.unwrap();
            let mut bytes = vec![0_u8; 4096];
            let length = first.read(&mut bytes).await.unwrap();
            assert!(
                !String::from_utf8_lossy(&bytes[..length])
                    .to_ascii_lowercase()
                    .contains("x-transmission-session-id:")
            );
            first
                .write_all(b"HTTP/1.1 409 Conflict\r\nConnection: close\r\nX-Transmission-Session-Id: haven-session\r\nContent-Length: 0\r\n\r\n")
                .await
                .unwrap();

            let (mut retry, _) = listener.accept().await.unwrap();
            let length = retry.read(&mut bytes).await.unwrap();
            assert!(
                String::from_utf8_lossy(&bytes[..length])
                    .to_ascii_lowercase()
                    .contains("x-transmission-session-id: haven-session")
            );
            let body = r#"{"arguments":{"activeTorrentCount":2,"downloadSpeed":128}}"#;
            retry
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

        let mut target = target();
        target.base_url = format!("http://{address}");
        let sample = poll(&Client::new(), &target).await.unwrap();
        assert_eq!(sample.observations.len(), 3);
        server.await.unwrap();
    }
}

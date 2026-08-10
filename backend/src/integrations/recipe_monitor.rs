use anyhow::{Context, Result, bail};
use reqwest::{Client, RequestBuilder, Url};
use serde_json::{Map, Value};

use crate::{
    config::RecipeTargetConfig,
    domain::CapabilityValue,
    integration_recipes::{
        self, AuthRecipe, FieldRecipe, FieldValue, HttpMethod, OperationRecipe, ResponseKind,
    },
    integrations::ObservedCapability,
};

pub const MAX_RESPONSE_BYTES: usize = 1_048_576;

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
    let payload = execute(
        client,
        target,
        recipe,
        &recipe.path,
        recipe.method,
        recipe.body.as_ref(),
    )
    .await?;
    sample_from_payload(recipe, &payload)
}

pub async fn command(
    client: &Client,
    target: &RecipeTargetConfig,
    capability: &crate::domain::CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let recipe = integration_recipes::find(target.domain.trim())
        .with_context(|| format!("unknown integration recipe '{}'", target.domain))?;
    let command = recipe
        .commands
        .iter()
        .find(|command| &command.capability == capability)
        .context("integration capability is not commandable")?;
    let option = match value {
        CapabilityValue::Text(value) => value,
        _ => bail!("integration command must be a text option"),
    };
    let operation = command
        .requests
        .get(option)
        .with_context(|| format!("unsupported integration command '{option}'"))?;
    let payload = execute_operation(client, target, recipe, operation).await?;
    if let Some(error) = payload.get("error") {
        bail!("{} rejected the command: {error}", recipe.domain);
    }
    if let Some(result) = payload.get("result").and_then(Value::as_str)
        && result != "success"
    {
        bail!("{} rejected the command: {result}", recipe.domain);
    }
    Ok(())
}

async fn execute_operation(
    client: &Client,
    target: &RecipeTargetConfig,
    recipe: &integration_recipes::IntegrationRecipe,
    operation: &OperationRecipe,
) -> Result<Value> {
    execute(
        client,
        target,
        recipe,
        &operation.path,
        operation.method,
        operation.body.as_ref(),
    )
    .await
}

async fn execute(
    client: &Client,
    target: &RecipeTargetConfig,
    recipe: &integration_recipes::IntegrationRecipe,
    path: &str,
    method: HttpMethod,
    body: Option<&Value>,
) -> Result<Value> {
    let initial_request = request_parts(client, target, recipe, path, method, body)?;
    let mut response = initial_request
        .send()
        .await
        .with_context(|| format!("{} request failed", recipe.domain))?;
    if recipe.domain == "transmission"
        && response.status() == reqwest::StatusCode::CONFLICT
        && let Some(session) = response.headers().get("X-Transmission-Session-Id").cloned()
    {
        response = request_parts(client, target, recipe, path, method, body)?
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
    let payload = parse_response(recipe.response, &bytes)?;
    Ok(payload)
}

pub fn webhook(target: &RecipeTargetConfig, payload: &Value) -> Result<RecipeSample> {
    let recipe = integration_recipes::find(target.domain.trim())
        .with_context(|| format!("unknown integration recipe '{}'", target.domain))?;
    if recipe.delivery != integration_recipes::DeliveryKind::Webhook {
        bail!("integration recipe does not accept webhooks");
    }
    sample_from_payload(recipe, payload)
}

fn sample_from_payload(
    recipe: &integration_recipes::IntegrationRecipe,
    payload: &Value,
) -> Result<RecipeSample> {
    let mut observations = vec![ObservedCapability {
        name: None,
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
            .filter_map(|field| extract(field, payload)),
    );
    if recipe.auto_map {
        append_automatic_observations(&mut observations, payload);
    }
    observations.extend(recipe.commands.iter().map(|command| ObservedCapability {
        name: Some(command.name.clone()),
        kind: command.capability.clone(),
        value: CapabilityValue::Text("ready".into()),
        unit: None,
        writable: true,
        options: command.options.clone(),
    }));
    Ok(RecipeSample {
        protocol: recipe.domain.clone(),
        manufacturer: recipe.manufacturer.clone(),
        model: recipe.model.clone(),
        observations,
    })
}

#[cfg(test)]
fn request(
    client: &Client,
    target: &RecipeTargetConfig,
    recipe: &integration_recipes::IntegrationRecipe,
) -> Result<RequestBuilder> {
    request_parts(
        client,
        target,
        recipe,
        &recipe.path,
        recipe.method,
        recipe.body.as_ref(),
    )
}

fn request_parts(
    client: &Client,
    target: &RecipeTargetConfig,
    recipe: &integration_recipes::IntegrationRecipe,
    path: &str,
    method: HttpMethod,
    body: Option<&Value>,
) -> Result<RequestBuilder> {
    let mut url = endpoint(&target.base_url, path)?;
    if let AuthRecipe::Query { name } = &recipe.auth {
        url.query_pairs_mut().append_pair(name, target.token.trim());
    }
    for (name, value) in &recipe.query {
        url.query_pairs_mut().append_pair(name, value);
    }
    let mut request = match method {
        HttpMethod::Get => client.get(url),
        HttpMethod::Post => client.post(url),
    };
    request = match &recipe.auth {
        AuthRecipe::Auto => {
            if !target.token.trim().is_empty() {
                request.bearer_auth(target.token.trim())
            } else if !target.username.trim().is_empty() {
                request.basic_auth(target.username.trim(), Some(target.password.trim()))
            } else {
                request
            }
        }
        AuthRecipe::None | AuthRecipe::Query { .. } => request,
        AuthRecipe::Bearer => request.bearer_auth(target.token.trim()),
        AuthRecipe::Basic => {
            request.basic_auth(target.username.trim(), Some(target.password.trim()))
        }
        AuthRecipe::Header { name } => request.header(name, target.token.trim()),
    };
    if let Some(body) = body {
        request = request.json(body);
    }
    for (name, value) in &recipe.headers {
        request = request.header(name, value);
    }
    Ok(request.header("User-Agent", "Haven/0.1 home-automation"))
}

fn parse_response(kind: ResponseKind, bytes: &[u8]) -> Result<Value> {
    match kind {
        ResponseKind::Json => serde_json::from_slice(bytes).context("invalid JSON response"),
        ResponseKind::Xml => parse_xml(bytes),
        ResponseKind::Text => Ok(parse_text(&String::from_utf8_lossy(bytes))),
    }
}

fn parse_xml(bytes: &[u8]) -> Result<Value> {
    use quick_xml::{Reader, events::Event};

    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(true);
    let mut current = None::<String>;
    let mut values = Map::new();
    loop {
        match reader.read_event().context("invalid XML response")? {
            Event::Start(tag) => {
                current = Some(String::from_utf8_lossy(tag.name().as_ref()).into_owned());
            }
            Event::Text(text) => {
                if let Some(name) = &current {
                    values.insert(
                        name.clone(),
                        Value::String(text.decode().context("invalid XML text")?.into_owned()),
                    );
                }
            }
            Event::End(_) => current = None,
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(Value::Object(values))
}

fn parse_text(text: &str) -> Value {
    let mut values = Map::new();
    for line in text.lines().take(256) {
        let Some((key, value)) = line.split_once('=').or_else(|| line.split_once(':')) else {
            continue;
        };
        let key = key.trim();
        if !key.is_empty() && key.len() <= 100 {
            values.insert(
                key.to_owned(),
                Value::String(value.trim().chars().take(256).collect()),
            );
        }
    }
    if values.is_empty() {
        values.insert(
            "text".into(),
            Value::String(text.trim().chars().take(256).collect()),
        );
    }
    Value::Object(values)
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
        name: field.name.clone(),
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

fn append_automatic_observations(output: &mut Vec<ObservedCapability>, payload: &Value) {
    const MAX_AUTOMATIC_FIELDS: usize = 32;
    let mut leaves = Vec::new();
    collect_leaves(payload, "", &mut leaves, MAX_AUTOMATIC_FIELDS * 8);
    for (key, value) in leaves {
        if output.len() > MAX_AUTOMATIC_FIELDS {
            break;
        }
        let normalized = key.to_ascii_lowercase().replace(['-', ' ', '.'], "_");
        let Some((kind, unit)) = automatic_kind(&normalized) else {
            continue;
        };
        if output.iter().any(|observation| observation.kind == kind) {
            continue;
        }
        let capability_value = if matches!(kind, crate::domain::CapabilityKind::Connectivity) {
            json_boolean(value).map(CapabilityValue::Boolean)
        } else if matches!(
            kind,
            crate::domain::CapabilityKind::Enumeration | crate::domain::CapabilityKind::Text
        ) {
            json_text(value).map(CapabilityValue::Text)
        } else {
            json_number(value).map(CapabilityValue::Number)
        };
        if let Some(value) = capability_value {
            output.push(ObservedCapability {
                name: None,
                kind,
                value,
                unit: unit.map(str::to_owned),
                writable: false,
                options: Vec::new(),
            });
        }
    }
}

fn collect_leaves<'a>(
    value: &'a Value,
    key: &str,
    output: &mut Vec<(String, &'a Value)>,
    limit: usize,
) {
    if output.len() >= limit {
        return;
    }
    match value {
        Value::Object(values) => {
            for (child_key, child) in values {
                collect_leaves(child, child_key, output, limit);
                if output.len() >= limit {
                    break;
                }
            }
        }
        Value::Array(values) => {
            for child in values.iter().take(8) {
                collect_leaves(child, key, output, limit);
                if output.len() >= limit {
                    break;
                }
            }
        }
        _ => output.push((key.to_owned(), value)),
    }
}

fn automatic_kind(key: &str) -> Option<(crate::domain::CapabilityKind, Option<&'static str>)> {
    use crate::domain::CapabilityKind;
    let mapped = match key {
        "temperature" | "temp" | "air_temperature" | "current_temperature" => {
            (CapabilityKind::Temperature, Some("°C"))
        }
        "humidity" | "relative_humidity" => (CapabilityKind::Humidity, Some("%")),
        "power" | "power_w" | "active_power" => (CapabilityKind::Power, Some("W")),
        "energy" | "energy_kwh" | "total_energy" => (CapabilityKind::Energy, Some("kWh")),
        "battery" | "battery_level" | "battery_percent" => (CapabilityKind::Battery, Some("%")),
        "voltage" => (CapabilityKind::Voltage, Some("V")),
        "current" => (CapabilityKind::Current, Some("A")),
        "co2" | "carbon_dioxide" => (CapabilityKind::CarbonDioxide, Some("ppm")),
        "pm1" => (CapabilityKind::Pm1, Some("µg/m³")),
        "pm25" | "pm2_5" => (CapabilityKind::Pm25, Some("µg/m³")),
        "pm10" => (CapabilityKind::Pm10, Some("µg/m³")),
        "pressure" | "atmospheric_pressure" => (CapabilityKind::AtmosphericPressure, Some("hPa")),
        "illuminance" | "lux" => (CapabilityKind::Illuminance, Some("lx")),
        "signal_strength" | "rssi" => (CapabilityKind::SignalStrength, Some("dBm")),
        "wind_speed" => (CapabilityKind::WindSpeed, Some("m/s")),
        "wind_direction" => (CapabilityKind::WindDirection, Some("°")),
        "uv" | "uv_index" => (CapabilityKind::UvIndex, None),
        "aqi" | "air_quality_index" => (CapabilityKind::Aqi, None),
        "status" | "state" => (CapabilityKind::Enumeration, None),
        "online" | "connected" | "connectivity" => (CapabilityKind::Connectivity, None),
        "count" | "total" => (CapabilityKind::Count, None),
        _ => return None,
    };
    Some(mapped)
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
            webhook_secret: String::new(),
        }
    }

    #[test]
    fn extracts_typed_values_from_fallback_pointers() {
        let field = FieldRecipe {
            name: None,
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

    #[test]
    fn every_compiled_recipe_builds_a_bounded_request() {
        let client = Client::new();
        for recipe in integration_recipes::all() {
            let mut target = target();
            target.domain = recipe.domain.clone();
            let built = request(&client, &target, recipe).unwrap().build().unwrap();
            assert!(built.url().has_host(), "{} has a host", recipe.domain);
            assert!(
                built.url().as_str().len() < 2_500,
                "{} URL is bounded",
                recipe.domain
            );
        }
    }

    #[test]
    fn automatic_mapping_is_typed_bounded_and_deduplicated() {
        let mut observations = Vec::new();
        append_automatic_observations(
            &mut observations,
            &serde_json::json!({
                "current_temperature": 21.5,
                "temperature": 22.0,
                "humidity": "48",
                "battery_percent": 91,
                "status": "online"
            }),
        );
        assert_eq!(observations.len(), 4);
        assert_eq!(
            observations
                .iter()
                .find(|item| item.kind == crate::domain::CapabilityKind::Humidity)
                .unwrap()
                .value,
            CapabilityValue::Number(48.0)
        );
    }

    #[test]
    fn parses_bounded_xml_and_text_payloads() {
        let xml = parse_response(
            ResponseKind::Xml,
            br#"<status><temperature>21.5</temperature><humidity>48</humidity></status>"#,
        )
        .unwrap();
        assert_eq!(xml.pointer("/temperature").unwrap(), "21.5");
        let text = parse_response(ResponseKind::Text, b"power=42\nstate: online").unwrap();
        assert_eq!(text.pointer("/power").unwrap(), "42");
    }

    #[test]
    fn webhook_payload_uses_the_same_typed_pipeline() {
        let mut target = target();
        target.domain = "abode".into();
        target.base_url.clear();
        target.webhook_secret = "sixteen-byte-secret".into();
        let sample = webhook(
            &target,
            &serde_json::json!({"temperature": 21.5, "battery_percent": 90}),
        )
        .unwrap();
        assert_eq!(sample.protocol, "abode");
        assert!(
            sample
                .observations
                .iter()
                .any(|value| value.kind == crate::domain::CapabilityKind::Temperature)
        );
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
            let body = r#"{"jsonrpc":"2.0","result":{"active_torrent_count":2,"download_speed":128,"upload_speed":64},"id":1}"#;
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
        assert_eq!(sample.observations.len(), 5);
        let data_rates = sample
            .observations
            .iter()
            .filter(|observation| observation.kind == crate::domain::CapabilityKind::DataRate)
            .collect::<Vec<_>>();
        assert_eq!(data_rates.len(), 2);
        assert_eq!(data_rates[0].name.as_deref(), Some("Download rate"));
        assert_eq!(data_rates[1].name.as_deref(), Some("Upload rate"));
        let command = sample
            .observations
            .iter()
            .find(|observation| observation.kind == crate::domain::CapabilityKind::RemoteCommand)
            .unwrap();
        assert!(command.writable);
        assert_eq!(
            command.options,
            ["start_all", "pause_all", "reannounce_all"]
        );
        server.await.unwrap();
    }

    #[tokio::test]
    async fn transmission_commands_retry_the_session_challenge() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let mut bytes = vec![0_u8; 4096];
            let (mut first, _) = listener.accept().await.unwrap();
            let _ = first.read(&mut bytes).await.unwrap();
            first
                .write_all(b"HTTP/1.1 409 Conflict\r\nConnection: close\r\nX-Transmission-Session-Id: command-session\r\nContent-Length: 0\r\n\r\n")
                .await
                .unwrap();

            let (mut retry, _) = listener.accept().await.unwrap();
            let length = retry.read(&mut bytes).await.unwrap();
            let request = String::from_utf8_lossy(&bytes[..length]);
            assert!(request.contains("command-session"));
            assert!(request.contains(r#""method":"torrent_stop""#));
            let body = r#"{"jsonrpc":"2.0","result":{},"id":3}"#;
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
        command(
            &Client::new(),
            &target,
            &crate::domain::CapabilityKind::RemoteCommand,
            &CapabilityValue::Text("pause_all".into()),
        )
        .await
        .unwrap();
        server.await.unwrap();
    }
}

use axum::http::StatusCode;
use serde_json::Value;

use crate::{AppState, CapabilityKind, CapabilityValue, integrations};

use super::CapabilityCommandTarget;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("netatmo") {
        return Ok(false);
    }
    command(state, target, value).await?;
    Ok(true)
}

async fn command(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let id = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("netatmo:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let mut config = state.config.load().netatmo.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = crate::netatmo_runtime::devices(state)
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let home_id = device
        .home_id
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let client = integrations::netatmo::Client::new(config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if config.expires_at <= chrono::Utc::now().timestamp() + 120 {
        config = crate::netatmo_runtime::refresh(state, &client)
            .await
            .map_err(map_error)?;
    }
    send(&client, &config, &device, home_id, id, target, value)
        .await
        .map_err(map_error)
}

#[allow(clippy::too_many_arguments)]
async fn send(
    client: &integrations::netatmo::Client,
    config: &crate::config::NetatmoConfig,
    device: &integrations::netatmo::DeviceSnapshot,
    home_id: &str,
    id: &str,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), integrations::netatmo::Error> {
    match target.capability.kind {
        CapabilityKind::TargetTemperature | CapabilityKind::ClimatePreset => {
            send_climate(client, config, device, home_id, id, target, value).await
        }
        _ => send_module(client, config, home_id, id, target, value).await,
    }
}

async fn send_climate(
    client: &integrations::netatmo::Client,
    config: &crate::config::NetatmoConfig,
    device: &integrations::netatmo::DeviceSnapshot,
    home_id: &str,
    id: &str,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), integrations::netatmo::Error> {
    if target.capability.kind == CapabilityKind::TargetTemperature {
        let temperature = value.number().ok_or_else(invalid_value)?;
        return client
            .set_room(config, home_id, id, "manual", Some(temperature))
            .await;
    }
    let CapabilityValue::Text(mode) = value else {
        return Err(invalid_value());
    };
    if !matches!(
        mode.as_str(),
        "schedule" | "away" | "hg" | "manual" | "home" | "off" | "max"
    ) {
        return Err(invalid_value());
    }
    if device.family == integrations::netatmo::DeviceFamily::Home {
        client.set_home_mode(config, home_id, mode).await
    } else {
        client.set_room(config, home_id, id, mode, None).await
    }
}

async fn send_module(
    client: &integrations::netatmo::Client,
    config: &crate::config::NetatmoConfig,
    home_id: &str,
    id: &str,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), integrations::netatmo::Error> {
    match target.capability.kind {
        CapabilityKind::Enumeration => {
            let CapabilityValue::Text(mode) = value else {
                return Err(invalid_value());
            };
            if !target
                .capability
                .options
                .iter()
                .any(|option| option == "auto")
                || !matches!(mode.as_str(), "auto" | "on" | "off")
            {
                return Err(invalid_value());
            }
            client
                .set_module_value(
                    config,
                    home_id,
                    id,
                    "floodlight",
                    Value::String(mode.clone()),
                )
                .await
        }
        CapabilityKind::GenericBoolean => {
            let state = if value.boolean().ok_or_else(invalid_value)? {
                "on"
            } else {
                "off"
            };
            client
                .set_module_value(
                    config,
                    home_id,
                    id,
                    "monitoring",
                    Value::String(state.into()),
                )
                .await
        }
        CapabilityKind::Switch => {
            let state = value.boolean().ok_or_else(invalid_value)?;
            client
                .set_module_value(config, home_id, id, "on", Value::Bool(state))
                .await
        }
        CapabilityKind::Brightness => {
            let brightness = value.number().ok_or_else(invalid_value)?;
            client
                .set_module_value(config, home_id, id, "brightness", Value::from(brightness))
                .await
        }
        _ => Err(invalid_value()),
    }
}

fn invalid_value() -> integrations::netatmo::Error {
    integrations::netatmo::Error::Invalid("unsupported capability value".into())
}

fn map_error(error: integrations::netatmo::Error) -> StatusCode {
    tracing::warn!(%error, "Netatmo command failed");
    match error {
        integrations::netatmo::Error::Authentication => StatusCode::UNAUTHORIZED,
        integrations::netatmo::Error::Forbidden => StatusCode::FORBIDDEN,
        integrations::netatmo::Error::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        integrations::netatmo::Error::Invalid(message)
            if message == "unsupported capability value" =>
        {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        _ => StatusCode::BAD_GATEWAY,
    }
}

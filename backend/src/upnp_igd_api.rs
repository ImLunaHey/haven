use crate::{
    AppState, DeleteUpnpPortMappingInput, UpnpGatewayOverview, UpnpPortMappingInput,
    activity_runtime::record_activity, domain::RealtimeEvent, integrations::upnp,
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

type ApiError = (StatusCode, String);

pub(crate) async fn gateways(
    State(state): State<AppState>,
) -> Result<Json<UpnpGatewayOverview>, ApiError> {
    overview(&state).await.map(Json)
}

pub(crate) async fn create_mapping(
    State(state): State<AppState>,
    Path(gateway_id): Path<String>,
    Json(input): Json<UpnpPortMappingInput>,
) -> Result<Json<UpnpGatewayOverview>, ApiError> {
    let device = gateway(&state, &gateway_id).await?;
    upnp::add_mapping(&client(&state)?, &device, &input)
        .await
        .map_err(|error| command_error(error, "add"))?;
    record_activity(
        &state,
        "network",
        format!(
            "Opened {} port {}",
            input.protocol.as_igd(),
            input.external_port
        ),
        format!("{} requested a local gateway mapping.", device.name),
        format!(
            "Traffic now routes to {}:{}.",
            input.internal_client, input.internal_port
        ),
    )
    .await;
    let _ = state.tx.send(RealtimeEvent::NetworkChanged);
    overview(&state).await.map(Json)
}

pub(crate) async fn remove_mapping(
    State(state): State<AppState>,
    Path(gateway_id): Path<String>,
    Json(input): Json<DeleteUpnpPortMappingInput>,
) -> Result<Json<UpnpGatewayOverview>, ApiError> {
    let device = gateway(&state, &gateway_id).await?;
    upnp::delete_mapping(&client(&state)?, &device, &input)
        .await
        .map_err(|error| command_error(error, "remove"))?;
    record_activity(
        &state,
        "network",
        format!(
            "Closed {} port {}",
            input.protocol.as_igd(),
            input.external_port
        ),
        format!("{} received a local gateway update.", device.name),
        "The selected external port mapping was removed.".into(),
    )
    .await;
    let _ = state.tx.send(RealtimeEvent::NetworkChanged);
    overview(&state).await.map(Json)
}

async fn overview(state: &AppState) -> Result<UpnpGatewayOverview, ApiError> {
    let status = state.upnp.status().await;
    if !state.config.load().upnp.enabled {
        return Ok(UpnpGatewayOverview {
            status: "disabled".into(),
            gateways: Vec::new(),
        });
    }
    let client = client(state)?;
    let mut gateways = Vec::new();
    for device in state.upnp.devices().await {
        if let Some(gateway) = upnp::describe_gateway(&client, &device).await {
            gateways.push(gateway);
        }
    }
    gateways.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(UpnpGatewayOverview { status, gateways })
}

async fn gateway(state: &AppState, gateway_id: &str) -> Result<upnp::UpnpDevice, ApiError> {
    if !valid_gateway_id(gateway_id) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid gateway id".into(),
        ));
    }
    let device = state
        .upnp
        .device(gateway_id)
        .await
        .ok_or((StatusCode::NOT_FOUND, "Gateway not found".into()))?;
    if device.connection_service().is_none() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Device is not an internet gateway".into(),
        ));
    }
    Ok(device)
}

fn valid_gateway_id(value: &str) -> bool {
    value.starts_with("upnp:") && (6..=200).contains(&value.len())
}

fn client(state: &AppState) -> Result<reqwest::Client, ApiError> {
    let config = state.config.load().upnp.clone();
    if !config.enabled {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "UPnP is disabled".into()));
    }
    upnp::client(&config).map_err(|error| {
        tracing::warn!(%error, "could not create UPnP gateway client");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not create the local gateway client".into(),
        )
    })
}

fn command_error(error: anyhow::Error, action: &str) -> ApiError {
    tracing::warn!(%error, action, "UPnP gateway command failed");
    (
        StatusCode::BAD_GATEWAY,
        format!("The gateway could not {action} that port mapping"),
    )
}

#[cfg(test)]
mod tests {
    use super::valid_gateway_id;

    #[test]
    fn gateway_ids_must_remain_protocol_scoped() {
        assert!(valid_gateway_id("upnp:gateway"));
        assert!(!valid_gateway_id("upnp:"));
        assert!(!valid_gateway_id("gateway"));
    }
}

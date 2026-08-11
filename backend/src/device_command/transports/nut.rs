use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode,
    domain::{CapabilityKind, CapabilityValue},
    integration_ingest::ingest_observations_with_metadata,
    integrations::nut,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("nut") {
        return Ok(false);
    }
    if target.capability.kind != CapabilityKind::UpsCommand {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let id = nut::parse_address(address).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().nut.clone();
    let device = config
        .devices
        .iter()
        .find(|device| device.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let command = match value {
        CapabilityValue::Text(command) => command,
        _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
    };
    nut::command(device, config.timeout_seconds, command)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = id, command, "NUT UPS command failed");
            StatusCode::BAD_GATEWAY
        })?;
    let snapshot = nut::poll(device, config.timeout_seconds)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = id, "NUT command refresh failed");
            StatusCode::BAD_GATEWAY
        })?;
    ingest_observations_with_metadata(
        state,
        address,
        &device.name,
        "nut",
        None,
        snapshot.manufacturer,
        snapshot.model,
        snapshot.observations,
    )
    .await;
    Ok(true)
}

use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata,
    integrations::tasmota,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("tasmota") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let (configured_id, component) =
        tasmota::parse_address(address).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().tasmota.clone();
    let device = config
        .devices
        .iter()
        .find(|device| device.id == configured_id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = tasmota::client(device, &config).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tasmota::command(&client, component, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = configured_id, component, "Tasmota command failed");
            StatusCode::BAD_GATEWAY
        })?;
    let observation = tasmota::observe(&client, device).await.map_err(|error| {
        tracing::warn!(%error, device = configured_id, "Tasmota command refresh failed");
        StatusCode::BAD_GATEWAY
    })?;
    let batch = observation
        .batches
        .into_iter()
        .find(|batch| batch.address == address)
        .ok_or(StatusCode::BAD_GATEWAY)?;
    ingest_observations_with_metadata(
        state,
        &batch.address,
        &batch.name,
        "tasmota",
        None,
        Some("Tasmota".into()),
        observation.model,
        batch.observations,
    )
    .await;
    Ok(true)
}

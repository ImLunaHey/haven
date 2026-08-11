use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata, integrations::lifx,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("lifx") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let id = lifx::parse_address(address).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().lifx.clone();
    let device = config
        .devices
        .iter()
        .find(|device| device.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = lifx::client(device, &config).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    lifx::command(
        &client,
        &target.capability.name,
        &target.capability.kind,
        value,
    )
    .await
    .map_err(|error| {
        tracing::warn!(%error, device = id, "LIFX command failed");
        StatusCode::BAD_GATEWAY
    })?;
    let observation = lifx::observe(&client, device).await.map_err(|error| {
        tracing::warn!(%error, device = id, "LIFX command refresh failed");
        StatusCode::BAD_GATEWAY
    })?;
    ingest_observations_with_metadata(
        state,
        &observation.batch.address,
        &observation.batch.name,
        "lifx",
        None,
        Some(observation.profile.vendor_name),
        Some(observation.profile.product_name),
        observation.batch.observations,
    )
    .await;
    Ok(true)
}

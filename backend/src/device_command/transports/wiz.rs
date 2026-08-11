use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata, integrations::wiz,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("wiz") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let id = wiz::parse_address(address).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().wiz.clone();
    let device = config
        .devices
        .iter()
        .find(|device| device.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = wiz::client(device, &config).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    wiz::command(&client, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = id, "WiZ command failed");
            StatusCode::BAD_GATEWAY
        })?;
    let observation = wiz::observe(&client, device).await.map_err(|error| {
        tracing::warn!(%error, device = id, "WiZ command refresh failed");
        StatusCode::BAD_GATEWAY
    })?;
    ingest_observations_with_metadata(
        state,
        &observation.batch.address,
        &observation.batch.name,
        "wiz",
        None,
        Some("WiZ".into()),
        observation.model,
        observation.batch.observations,
    )
    .await;
    Ok(true)
}

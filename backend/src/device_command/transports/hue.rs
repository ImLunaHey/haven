use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata, integrations::hue,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("hue") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let (bridge_id, component) =
        hue::parse_address(address).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().hue.clone();
    let bridge = config
        .bridges
        .iter()
        .find(|bridge| bridge.id == bridge_id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = hue::client(bridge, &config).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    hue::command(&client, component, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, bridge = bridge_id, component, "Hue command failed");
            StatusCode::BAD_GATEWAY
        })?;
    let observation = hue::observe(&client, bridge).await.map_err(|error| {
        tracing::warn!(%error, bridge = bridge_id, "Hue command refresh failed");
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
        "hue",
        None,
        batch.manufacturer,
        batch.model,
        batch.observations,
    )
    .await;
    Ok(true)
}

use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata, integrations::roku,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("roku") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device = state
        .roku_devices
        .read()
        .await
        .get(address)
        .cloned()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let config = state.config.load().roku.clone();
    roku::command(&config, &device, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, roku = %device.id, "Roku command failed");
            StatusCode::BAD_GATEWAY
        })?;
    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
    let (snapshot, observations) = roku::observe(&config, &device).await.map_err(|error| {
        tracing::warn!(%error, roku = %device.id, "Roku refresh failed");
        StatusCode::BAD_GATEWAY
    })?;
    ingest_observations_with_metadata(
        state,
        address,
        &snapshot.name,
        "roku",
        None,
        Some(snapshot.manufacturer),
        snapshot.model,
        observations,
    )
    .await;
    Ok(true)
}

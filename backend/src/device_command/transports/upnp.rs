use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata, integrations::upnp,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("upnp") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device = state
        .upnp_devices
        .read()
        .await
        .get(address)
        .cloned()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let config = state.config.load().upnp.clone();
    let client = upnp::client(&config).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    upnp::command(&client, &device, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = %device.name, "UPnP media command failed");
            StatusCode::BAD_GATEWAY
        })?;
    let observations = upnp::observe(&client, &device).await;
    ingest_observations_with_metadata(
        state,
        address,
        &device.name,
        "upnp",
        None,
        device.manufacturer,
        device.model,
        observations,
    )
    .await;
    Ok(true)
}

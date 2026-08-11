use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata,
    integrations::google_cast,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("google_cast") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device = state
        .google_cast_devices
        .read()
        .await
        .get(address)
        .cloned()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    google_cast::command(&device, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = %device.name, "Google Cast command failed");
            StatusCode::BAD_GATEWAY
        })?;
    let observations = google_cast::observe(&device).await.map_err(|error| {
        tracing::warn!(%error, device = %device.name, "Google Cast refresh failed");
        StatusCode::BAD_GATEWAY
    })?;
    ingest_observations_with_metadata(
        state,
        address,
        &device.name,
        "google_cast",
        None,
        Some("Google".into()),
        device.model,
        observations,
    )
    .await;
    Ok(true)
}

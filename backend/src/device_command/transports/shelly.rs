use crate::{
    AppState, StatusCode,
    integration_ingest::ingest_observations_with_metadata,
    integrations::shelly::{self, ShellyClient},
};

use super::CapabilityCommandTarget;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("shelly") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let (configured_id, component) =
        shelly::parse_address(address).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().shelly.clone();
    let device = config
        .devices
        .iter()
        .find(|device| device.id == configured_id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = ShellyClient::connect(device, &config).await.map_err(|error| {
        tracing::warn!(%error, device = configured_id, "could not create Shelly command client");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    shelly::command(&client, component, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device = configured_id, component, "Shelly command failed");
            StatusCode::BAD_GATEWAY
        })?;
    refresh_component(state, &client, device, address).await?;
    Ok(true)
}

async fn refresh_component(
    state: &AppState,
    client: &ShellyClient,
    device: &crate::config::ShellyDeviceConfig,
    address: &str,
) -> Result<(), StatusCode> {
    let (info, batches) = shelly::observe(client, device).await.map_err(|error| {
        tracing::warn!(%error, device = %device.id, "Shelly command succeeded but refresh failed");
        StatusCode::BAD_GATEWAY
    })?;
    let batch = batches
        .into_iter()
        .find(|batch| batch.address == address)
        .ok_or(StatusCode::BAD_GATEWAY)?;
    ingest_observations_with_metadata(
        state,
        &batch.address,
        &batch.name,
        "shelly",
        None,
        Some("Shelly".into()),
        Some(info.model),
        batch.observations,
    )
    .await;
    Ok(())
}

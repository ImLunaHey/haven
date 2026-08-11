use super::CapabilityCommandTarget;
use crate::{AppState, StatusCode, domain::CapabilityValue};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("esphome") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    state
        .esphome
        .command(address, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, address, "ESPHome command failed");
            StatusCode::BAD_GATEWAY
        })?;
    Ok(true)
}

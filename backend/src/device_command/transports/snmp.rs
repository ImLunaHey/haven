use crate::*;

use super::CapabilityCommandTarget;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("snmp") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().snmp.clone();
    let device = config
        .devices
        .iter()
        .find(|device| integrations::snmp::address(&device.id) == address)
        .ok_or(StatusCode::NOT_FOUND)?;
    integrations::snmp::command(
        device,
        &target.capability.name,
        &target.capability.kind,
        value,
        config.timeout_seconds,
    )
    .await
    .map_err(|error| {
        tracing::warn!(%error, "SNMP capability command failed");
        StatusCode::BAD_GATEWAY
    })?;
    Ok(true)
}

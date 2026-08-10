use crate::*;

use super::CapabilityCommandTarget;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    let Some(address) = target.address.as_deref() else {
        return Ok(false);
    };
    let Some((adapter, adapter_address)) = address.split_once(':') else {
        return Ok(false);
    };
    state
        .adapter_tx
        .send(integrations::AdapterCommand {
            command_id: Uuid::new_v4(),
            adapter: adapter.into(),
            address: adapter_address.into(),
            capability: target.capability.kind.clone(),
            value: value.clone(),
            timestamp: Utc::now(),
        })
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(true)
}

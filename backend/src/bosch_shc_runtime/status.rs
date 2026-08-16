use crate::{
    AppState,
    integration_ingest::ingest_availability,
    integrations::bosch_shc::{self, BoschShcError},
};

use super::PROTOCOL;

pub(super) async fn record_failure(state: &AppState, controller_id: &str, error: &BoschShcError) {
    tracing::warn!(%error, controller = %controller_id, "Bosch controller event or refresh failed; retrying");
    let status = if matches!(error, BoschShcError::Authentication) {
        "authentication_required"
    } else {
        "error"
    };
    let unavailable = {
        let mut devices = state.bosch_shc.devices.write().await;
        devices
            .values_mut()
            .filter(|device| device.controller_config_id == controller_id)
            .map(|device| {
                device.available = false;
                bosch_shc::device_address(device)
            })
            .collect::<Vec<_>>()
    };
    for address in unavailable {
        ingest_availability(state, &address, false, PROTOCOL).await;
    }
    set_controller_status(state, controller_id, status).await;
}

pub(super) async fn set_controller_status(state: &AppState, controller_id: &str, value: &str) {
    let statuses = {
        let mut statuses = state.bosch_shc.controller_status.write().await;
        statuses.insert(controller_id.into(), value.into());
        statuses.values().cloned().collect::<Vec<_>>()
    };
    *state.bosch_shc.status.write().await =
        if statuses.iter().all(|status| status == "connected") {
            "connected"
        } else if statuses.iter().any(|status| status == "connected") {
            "degraded"
        } else if statuses
            .iter()
            .any(|status| status == "authentication_required")
        {
            "authentication_required"
        } else {
            "error"
        }
        .into();
}

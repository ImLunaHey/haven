use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().tp_link.clone();
    IntegrationControllerStatus {
        id: "tp_link".into(),
        name: "TP-Link Kasa / Tapo".into(),
        enabled: config.enabled,
        status: state.tp_link_status.read().await.clone(),
        detail: format!(
            "{} local device(s) configured across legacy and KLAP transports.",
            config.devices.len()
        ),
    }
}

use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().ring.clone();
    IntegrationControllerStatus {
        id: "ring".into(),
        name: "Ring".into(),
        enabled: config.enabled,
        status: state.ring_status.read().await.clone(),
        detail: if config.connected() {
            format!("Ring account {} connected.", config.username)
        } else {
            "Complete Ring account sign in to connect devices.".into()
        },
    }
}

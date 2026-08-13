use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    IntegrationControllerStatus {
        id: "gdacs".into(),
        name: "Global disaster alerts".into(),
        enabled: state.config.load().gdacs.enabled,
        status: state.gdacs_status.read().await.clone(),
        detail: "Official current multi-hazard alerts with configurable severity.".into(),
    }
}

use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().reolink.clone();
    IntegrationControllerStatus {
        id: "reolink".into(),
        name: "Reolink cameras".into(),
        enabled: config.enabled,
        status: state.reolink_status.read().await.clone(),
        detail: format!("{} local camera host(s) configured.", config.cameras.len()),
    }
}

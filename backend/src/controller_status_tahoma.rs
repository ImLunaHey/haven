use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().tahoma.clone();
    IntegrationControllerStatus {
        id: "tahoma".into(),
        name: "Somfy TaHoma local".into(),
        enabled: config.enabled,
        status: state.tahoma_status.read().await.clone(),
        detail: if config.host.trim().is_empty() || config.token.trim().is_empty() {
            "Add a local gateway origin and developer token to discover supported devices.".into()
        } else {
            format!(
                "Local gateway events are active with a {}-second recovery refresh.",
                config.poll_seconds
            )
        },
    }
}

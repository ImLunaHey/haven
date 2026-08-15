use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().nuki.clone();
    IntegrationControllerStatus {
        id: "nuki".into(),
        name: "Nuki Bridge".into(),
        enabled: config.enabled,
        status: state.nuki.status.read().await.clone(),
        detail: if config.bridges.is_empty() {
            "Add a local Nuki Bridge origin and API token.".into()
        } else {
            format!(
                "{} local bridge(s); access state recovers every {} seconds.",
                config.bridges.len(),
                config.poll_seconds
            )
        },
    }
}

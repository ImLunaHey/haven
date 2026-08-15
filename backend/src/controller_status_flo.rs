use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().flo.clone();
    IntegrationControllerStatus {
        id: "flo".into(),
        name: "Flo by Moen".into(),
        enabled: config.enabled,
        status: state.flo_status.read().await.clone(),
        detail: if config.username.trim().is_empty() || config.password.is_empty() {
            "Add Flo account credentials to discover water protection devices.".into()
        } else {
            format!(
                "Shutoff valves and leak telemetry refresh every {} seconds.",
                config.poll_seconds
            )
        },
    }
}

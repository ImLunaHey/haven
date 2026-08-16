use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().bosch_shc.clone();
    IntegrationControllerStatus {
        id: "bosch_shc".into(),
        name: "Bosch Smart Home Controller".into(),
        enabled: config.enabled,
        status: state.bosch_shc.status.read().await.clone(),
        detail: if config.controllers.is_empty() {
            "Pair a controller on the local network.".into()
        } else {
            format!(
                "{} paired controller(s); event stream with a {} second recovery refresh.",
                config.controllers.len(),
                config.poll_seconds
            )
        },
    }
}

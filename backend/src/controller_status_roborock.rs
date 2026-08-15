use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().roborock.clone();
    IntegrationControllerStatus {
        id: "roborock".into(),
        name: "Roborock".into(),
        enabled: config.enabled,
        status: state.roborock_status.read().await.clone(),
        detail: if config.connected() {
            format!("Roborock account {} connected.", config.email)
        } else {
            "Complete email-code sign in to connect Roborock.".into()
        },
    }
}

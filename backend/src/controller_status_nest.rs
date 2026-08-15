use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().nest.clone();
    IntegrationControllerStatus {
        id: "nest".into(),
        name: "Google Nest".into(),
        enabled: config.enabled,
        status: state.nest_status.read().await.clone(),
        detail: if !config.credentials_configured() {
            "Configure a Google Device Access project and OAuth client.".into()
        } else if !config.connected() {
            "Authorize Haven to access the Nest home.".into()
        } else if config.subscription_name.is_empty() {
            format!(
                "Devices refresh every {} seconds; Pub/Sub events are not configured.",
                config.poll_seconds
            )
        } else {
            format!(
                "Devices refresh every {} seconds with Pub/Sub camera events.",
                config.poll_seconds
            )
        },
    }
}

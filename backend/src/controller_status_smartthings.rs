use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().smartthings.clone();
    IntegrationControllerStatus {
        id: "smartthings".into(),
        name: "SmartThings".into(),
        enabled: config.enabled,
        status: state.smartthings_status.read().await.clone(),
        detail: if config.access_token.trim().is_empty() {
            "Connect an account to discover its locations and devices.".into()
        } else {
            format!(
                "Account devices refresh every {} seconds through the provider API.",
                config.poll_seconds
            )
        },
    }
}

use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().switchbot.clone();
    IntegrationControllerStatus {
        id: "switchbot".into(),
        name: "SwitchBot".into(),
        enabled: config.enabled,
        status: state.switchbot_status.read().await.clone(),
        detail: if config.token.trim().is_empty() || config.secret.trim().is_empty() {
            "Add an account token and client secret to discover supported devices.".into()
        } else {
            format!(
                "Locks, coverings, garage access and radiator controls refresh every {} seconds.",
                config.poll_seconds
            )
        },
    }
}

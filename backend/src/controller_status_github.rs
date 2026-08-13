use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = &state.config.load().github;
    IntegrationControllerStatus {
        id: "github".into(),
        name: "GitHub repository".into(),
        enabled: config.enabled,
        status: state.github_status.read().await.clone(),
        detail: if config.owner.trim().is_empty() || config.repository.trim().is_empty() {
            "Read-only repository status with optional private access.".into()
        } else {
            format!(
                "Monitoring {}/{} as read-only repository state.",
                config.owner, config.repository
            )
        },
    }
}

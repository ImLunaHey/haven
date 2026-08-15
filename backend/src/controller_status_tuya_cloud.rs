use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn statuses(state: &AppState) -> Vec<IntegrationControllerStatus> {
    let config = state.config.load();
    let tuya = config.tuya.clone();
    let smart_life = config.smart_life.clone();
    drop(config);
    vec![
        status(
            "tuya",
            "Tuya",
            &tuya,
            state.tuya_status.read().await.clone(),
        ),
        status(
            "smart_life",
            "Smart Life",
            &smart_life,
            state.smart_life_status.read().await.clone(),
        ),
    ]
}

fn status(
    id: &str,
    name: &str,
    config: &crate::config::TuyaCloudConfig,
    runtime_status: String,
) -> IntegrationControllerStatus {
    IntegrationControllerStatus {
        id: id.into(),
        name: name.into(),
        enabled: config.enabled,
        status: runtime_status,
        detail: if config.access_id.trim().is_empty() {
            "Link an app account through a provider cloud project.".into()
        } else {
            format!(
                "Linked account devices refresh every {} seconds in the {} region.",
                config.poll_seconds,
                config.region.replace('_', " ")
            )
        },
    }
}

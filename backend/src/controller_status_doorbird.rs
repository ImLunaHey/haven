use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().doorbird.clone();
    IntegrationControllerStatus {
        id: "doorbird".into(),
        name: "DoorBird".into(),
        enabled: config.enabled,
        status: state.doorbird_status.read().await.clone(),
        detail: if config.devices.is_empty() {
            "Add a DoorBird device user and local device origin.".into()
        } else {
            format!(
                "{} local door station(s) with event monitoring, protected relays, snapshots and talkback.",
                config.devices.len()
            )
        },
    }
}

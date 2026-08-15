use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let config = state.config.load().netatmo.clone();
    let count = state.netatmo_devices.read().await.len();
    IntegrationControllerStatus {
        id: "netatmo".into(),
        name: "Netatmo".into(),
        enabled: config.enabled,
        status: state.netatmo_status.read().await.clone(),
        detail: if config.connected() {
            format!("Netatmo Connect account linked; {count} device(s) retained.")
        } else {
            "Complete official Netatmo OAuth authorization to connect Energy, Security, Weather, and Aircare products.".into()
        },
    }
}

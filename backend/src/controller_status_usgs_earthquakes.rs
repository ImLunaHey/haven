use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    IntegrationControllerStatus {
        id: "usgs_earthquakes".into(),
        name: "USGS Earthquakes".into(),
        enabled: state.config.load().usgs_earthquakes.enabled,
        status: state.usgs_earthquakes_status.read().await.clone(),
        detail: "Official past-day GeoJSON feed with typed earthquake telemetry.".into(),
    }
}

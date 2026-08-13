use axum::{Json, extract::State};

use crate::{AppState, IntegrationControllerStatus, integrations::psn::PsnOverview};

pub(super) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let enabled = state.config.load().psn.enabled;
    IntegrationControllerStatus {
        id: "psn".into(),
        name: "PlayStation Network".into(),
        enabled,
        status: state.psn_status.read().await.clone(),
        detail:
            "Read-only cloud presence, current game, registered consoles, profile and trophies."
                .into(),
    }
}

pub(crate) async fn overview(State(state): State<AppState>) -> Json<Option<PsnOverview>> {
    Json(state.psn_overview.read().await.clone())
}

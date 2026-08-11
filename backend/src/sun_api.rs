use crate::{AppState, SunOverview};
use axum::{Json, extract::State};

pub(crate) async fn sun(State(state): State<AppState>) -> Json<Option<SunOverview>> {
    Json(state.astronomy.read().await.sun_overview.clone())
}

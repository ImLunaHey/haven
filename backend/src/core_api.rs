use crate::{
    AppState,
    domain::{EnergyOverview, Home, NetworkOverview},
    energy::build_energy_overview_with_poe,
};
use axum::{Json, extract::State};

pub(crate) async fn home(State(state): State<AppState>) -> Json<Home> {
    Json(state.home.read().await.clone())
}

pub(crate) async fn energy(State(state): State<AppState>) -> Json<EnergyOverview> {
    let home = state.home.read().await.clone();
    let poe_loads = state.poe_loads.read().await.clone();
    let daily_energy = crate::energy::daily_totals(&state, &home).await;
    let energy_config = state.config.load().energy.clone();
    Json(build_energy_overview_with_poe(
        &home,
        &poe_loads,
        &daily_energy,
        &energy_config,
    ))
}

pub(crate) async fn network(State(state): State<AppState>) -> Json<NetworkOverview> {
    Json(state.network.read().await.clone())
}

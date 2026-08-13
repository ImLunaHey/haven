use crate::{
    AppState,
    backup_api::platform_snapshot,
    domain::{EnergyTariff, EnergyTariffProvider, EnergyTariffSettings, UpdateEnergyTariffInput},
    energy::{providers, tariff as tariff_validation},
    storage,
};
use axum::{Json, extract::State, http::StatusCode};

type ApiError = (StatusCode, String);

pub(crate) async fn providers_list(
    State(state): State<AppState>,
) -> Json<Vec<EnergyTariffProvider>> {
    let config = state.config.load();
    Json(providers::catalogue(&config.energy.tariff_providers))
}

pub(crate) async fn tariff(State(state): State<AppState>) -> Json<EnergyTariff> {
    let settings = state.energy_tariff.read().await.clone();
    let config = state.config.load();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .unwrap_or_default();
    Json(
        providers::resolve(
            &client,
            &settings,
            &config.energy.tariff_providers,
            &config.energy.forecast_timezone,
        )
        .await,
    )
}

pub(crate) async fn settings(State(state): State<AppState>) -> Json<EnergyTariffSettings> {
    Json(state.energy_tariff.read().await.clone())
}

pub(crate) async fn update(
    State(state): State<AppState>,
    Json(input): Json<UpdateEnergyTariffInput>,
) -> Result<Json<EnergyTariffSettings>, ApiError> {
    let next = tariff_validation::validated(input)
        .map_err(|message| (StatusCode::UNPROCESSABLE_ENTITY, message.into()))?;
    let pool = state.pool.as_ref().ok_or_else(|| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "Energy tariff settings require the database to be available.".into(),
        )
    })?;
    let previous = state.energy_tariff.read().await.clone();
    *state.energy_tariff.write().await = next.clone();
    let snapshot = platform_snapshot(&state).await;
    if let Err(error) = storage::save(pool, &snapshot).await {
        *state.energy_tariff.write().await = previous;
        tracing::warn!(%error, "energy tariff persistence failed");
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            "The energy tariff could not be saved.".into(),
        ));
    }
    Ok(Json(next))
}

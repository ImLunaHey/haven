use crate::*;

pub(crate) async fn integration_settings(
    State(state): State<AppState>,
) -> Json<IntegrationSettings> {
    let config = state.config.load();
    Json(integration_settings_snapshot::snapshot(
        &config,
        state.config_path.is_some(),
    ))
}

pub(crate) async fn update_integration_settings(
    State(state): State<AppState>,
    Json(input): Json<UpdateIntegrationSettingsInput>,
) -> Result<Json<IntegrationSettings>, (StatusCode, String)> {
    let _guard = state.config_write_lock.lock().await;
    let path = writable_config_path(&state)?;
    let mut next = (*state.config.load_full()).clone();
    integration_settings_apply::apply_update(&mut next, input);
    let saved = save_config(next, path.clone()).await?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "integration configuration updated");
    Ok(Json(integration_settings_snapshot::snapshot(&saved, true)))
}

pub(crate) async fn register_hue_bridge(
    Json(input): Json<HueRegistrationInput>,
) -> Result<Json<HueRegistrationResult>, (StatusCode, String)> {
    let registration = integrations::hue::HueClient::register(
        input.base_url.trim(),
        input.verify_tls,
        input.timeout_seconds,
    )
    .await
    .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    Ok(Json(HueRegistrationResult {
        app_key: registration.app_key,
        client_key: registration.client_key,
    }))
}

pub(crate) async fn discover_hue_bridges()
-> Result<Json<Vec<HueBridgeCandidate>>, (StatusCode, String)> {
    let bridges = integrations::hue::discover(3)
        .await
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    Ok(Json(
        bridges
            .into_iter()
            .map(|bridge| HueBridgeCandidate {
                id: bridge.id,
                name: bridge.name,
                base_url: bridge.base_url,
                model: bridge.model,
            })
            .collect(),
    ))
}

pub(crate) async fn discover_shelly_devices()
-> Result<Json<Vec<integrations::shelly::ShellyCandidate>>, (StatusCode, String)> {
    integrations::shelly::discover(3)
        .await
        .map(Json)
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))
}

pub(crate) async fn discover_tp_link_devices(
    State(state): State<AppState>,
) -> Result<Json<Vec<integrations::tp_link::TpLinkCandidate>>, (StatusCode, String)> {
    let search_seconds = state.config.load().tp_link.search_seconds;
    let responses = integrations::tp_link::discover_legacy(search_seconds)
        .await
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    Ok(Json(
        responses
            .into_iter()
            .filter_map(|(address, response)| {
                integrations::tp_link::legacy_candidate(&address.to_string(), &response)
            })
            .collect(),
    ))
}

fn writable_config_path(state: &AppState) -> Result<std::path::PathBuf, (StatusCode, String)> {
    state.config_path.as_ref().map(|path| path.as_ref().clone()).ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing integrations."
                .into(),
        )
    })
}

async fn save_config(
    config: Config,
    path: std::path::PathBuf,
) -> Result<Config, (StatusCode, String)> {
    let save_path = path.clone();
    tokio::task::spawn_blocking(move || {
        config.save_path(&save_path)?;
        Ok::<Config, anyhow::Error>(config)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))
}

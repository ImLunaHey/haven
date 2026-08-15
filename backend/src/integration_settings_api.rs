use crate::*;

#[derive(Debug, Clone, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct RoborockCodeRequest {
    pub email: String,
    pub region: String,
}

#[derive(Debug, Clone, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct RoborockLoginInput {
    pub context: integrations::roborock::RoborockLoginContext,
    pub code: String,
}

pub type RingLoginInput = integrations::ring::RingLoginInput;
pub type RingLoginResult = integrations::ring::RingLoginResult;

pub(crate) async fn discover_nuki_bridges()
-> Result<Json<Vec<crate::integration_settings_nuki::NukiBridgeCandidate>>, (StatusCode, String)> {
    integrations::nuki::discover(10)
        .await
        .map(|bridges| {
            Json(
                bridges
                    .into_iter()
                    .map(
                        |bridge| crate::integration_settings_nuki::NukiBridgeCandidate {
                            id: bridge.id,
                            name: bridge.name,
                            host: bridge.host,
                        },
                    )
                    .collect(),
            )
        })
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))
}

pub(crate) async fn authorize_nuki_bridge(
    Json(input): Json<crate::integration_settings_nuki::NukiAuthorizationInput>,
) -> Result<Json<crate::integration_settings_nuki::NukiAuthorizationResult>, (StatusCode, String)> {
    integrations::nuki::authorize(&input.host, 35)
        .await
        .map(|token| Json(crate::integration_settings_nuki::NukiAuthorizationResult { token }))
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))
}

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
    let drop_netatmo_webhook = matches!(
        input,
        UpdateIntegrationSettingsInput::Netatmo {
            disconnect: true,
            ..
        }
    )
    .then(|| next.netatmo.clone())
    .filter(|config| config.connected() && !config.webhook_url.is_empty());
    integration_settings_apply::apply_update(&mut next, input);
    let saved = save_config(next, path.clone()).await?;
    state.config.store(Arc::new(saved.clone()));
    drop(_guard);
    if let Some(config) = drop_netatmo_webhook {
        match integrations::netatmo::Client::new(config.timeout_seconds) {
            Ok(client) => {
                if let Err(error) = client.drop_webhook(&config).await {
                    tracing::warn!(%error, "Netatmo webhook removal failed during local disconnect");
                }
            }
            Err(error) => tracing::warn!(%error, "Netatmo webhook removal client setup failed"),
        }
    }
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

pub(crate) async fn request_roborock_code(
    State(state): State<AppState>,
    Json(input): Json<RoborockCodeRequest>,
) -> Result<Json<integrations::roborock::RoborockLoginContext>, (StatusCode, String)> {
    let timeout = state.config.load().roborock.timeout_seconds;
    let client = integrations::roborock::Client::new(timeout).map_err(roborock_api_error)?;
    client
        .request_code(&input.email, &input.region)
        .await
        .map(Json)
        .map_err(roborock_api_error)
}

pub(crate) async fn complete_roborock_login(
    State(state): State<AppState>,
    Json(input): Json<RoborockLoginInput>,
) -> Result<Json<IntegrationSettings>, (StatusCode, String)> {
    let _guard = state.config_write_lock.lock().await;
    let path = writable_config_path(&state)?;
    let timeout = state.config.load().roborock.timeout_seconds;
    let client = integrations::roborock::Client::new(timeout).map_err(roborock_api_error)?;
    let login = client
        .login(input.context, &input.code)
        .await
        .map_err(roborock_api_error)?;
    let mut next = (*state.config.load_full()).clone();
    next.roborock.enabled = true;
    next.roborock.email = login.context.email;
    next.roborock.base_url = login.context.base_url;
    next.roborock.device_identifier = login.context.device_identifier;
    next.roborock.token = login.token;
    next.roborock.rriot_u = login.rriot_u;
    next.roborock.rriot_s = login.rriot_s;
    next.roborock.rriot_h = login.rriot_h;
    next.roborock.rriot_k = login.rriot_k;
    next.roborock.api_url = login.api_url;
    next.roborock.mqtt_url = login.mqtt_url;
    let saved = save_config(next, path).await?;
    state.config.store(Arc::new(saved.clone()));
    Ok(Json(integration_settings_snapshot::snapshot(&saved, true)))
}

pub(crate) async fn complete_ring_login(
    State(state): State<AppState>,
    Json(input): Json<RingLoginInput>,
) -> Result<Json<RingLoginResult>, (StatusCode, String)> {
    let _guard = state.config_write_lock.lock().await;
    let path = writable_config_path(&state)?;
    let timeout = state.config.load().ring.timeout_seconds;
    let client = integrations::ring::Client::new(timeout).map_err(ring_api_error)?;
    let hardware_id = input
        .hardware_id
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string().to_ascii_uppercase());
    let token = match client.login(&input, &hardware_id).await {
        Ok(token) => token,
        Err(integrations::ring::RingError::TwoFactorRequired) => {
            return Ok(Json(RingLoginResult {
                two_factor_required: true,
                hardware_id,
            }));
        }
        Err(error) => return Err(ring_api_error(error)),
    };
    let mut next = (*state.config.load_full()).clone();
    next.ring.enabled = true;
    next.ring.username = input.username.trim().to_owned();
    next.ring.hardware_id = hardware_id.clone();
    next.ring.access_token = token.access_token;
    next.ring.refresh_token = token.refresh_token;
    next.ring.expires_at = token.expires_at;
    let saved = save_config(next, path).await?;
    state.config.store(Arc::new(saved));
    Ok(Json(RingLoginResult {
        two_factor_required: false,
        hardware_id,
    }))
}

fn ring_api_error(error: integrations::ring::RingError) -> (StatusCode, String) {
    let status = match error {
        integrations::ring::RingError::Authentication => StatusCode::UNAUTHORIZED,
        integrations::ring::RingError::TwoFactorRequired => StatusCode::PRECONDITION_REQUIRED,
        integrations::ring::RingError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        integrations::ring::RingError::InvalidResponse(_) => StatusCode::UNPROCESSABLE_ENTITY,
        _ => StatusCode::BAD_GATEWAY,
    };
    (status, error.to_string())
}

fn roborock_api_error(error: integrations::roborock::RoborockError) -> (StatusCode, String) {
    let status = match error {
        integrations::roborock::RoborockError::Authentication => StatusCode::UNAUTHORIZED,
        integrations::roborock::RoborockError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        integrations::roborock::RoborockError::InvalidResponse(_) => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        _ => StatusCode::BAD_GATEWAY,
    };
    (status, error.to_string())
}

pub(crate) fn writable_config_path(
    state: &AppState,
) -> Result<std::path::PathBuf, (StatusCode, String)> {
    state.config_path.as_ref().map(|path| path.as_ref().clone()).ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing integrations."
                .into(),
        )
    })
}

pub(crate) async fn save_config(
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

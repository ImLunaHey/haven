use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};

use crate::{
    AppState, IntegrationSettings,
    integration_settings_bosch_shc::{BoschShcControllerCandidate, BoschShcPairingInput},
    integrations::bosch_shc,
};

pub(crate) async fn discover()
-> Result<Json<Vec<BoschShcControllerCandidate>>, (StatusCode, String)> {
    bosch_shc::discover(5)
        .await
        .map(|controllers| {
            Json(
                controllers
                    .into_iter()
                    .map(|controller| BoschShcControllerCandidate {
                        id: controller.id,
                        name: controller.name,
                        host: controller.host,
                    })
                    .collect(),
            )
        })
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))
}

pub(crate) async fn pair(
    State(state): State<AppState>,
    Json(input): Json<BoschShcPairingInput>,
) -> Result<Json<IntegrationSettings>, (StatusCode, String)> {
    let _guard = state.config_write_lock.lock().await;
    let path = crate::integration_settings_api::writable_config_path(&state)?;
    let current = state.config.load_full();
    if current
        .bosch_shc
        .controllers
        .iter()
        .any(|controller| controller.id != input.id && controller.host == input.host)
    {
        return Err((
            StatusCode::CONFLICT,
            "that Bosch controller address is already paired".into(),
        ));
    }
    let pairing = bosch_shc::pair(
        &bosch_shc::PairingRequest {
            id: input.id.trim().into(),
            name: input.name.trim().into(),
            host: input.host.trim().into(),
            system_password: input.system_password,
        },
        current.bosch_shc.timeout_seconds,
    )
    .await
    .map_err(pairing_error)?;
    let controller = crate::config::BoschShcControllerConfig {
        id: input.id.trim().into(),
        name: input.name.trim().into(),
        host: input.host.trim().into(),
        client_certificate: pairing.client_certificate,
        client_private_key: pairing.client_private_key,
    };
    let client = bosch_shc::Client::new(&controller, current.bosch_shc.timeout_seconds)
        .map_err(pairing_error)?;
    client.inventory().await.map_err(pairing_error)?;
    let mut next = (*current).clone();
    next.bosch_shc.enabled = true;
    next.bosch_shc
        .controllers
        .retain(|candidate| candidate.id != controller.id);
    next.bosch_shc.controllers.push(controller);
    let saved = crate::integration_settings_api::save_config(next, path.clone()).await?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "Bosch controller paired and configuration updated");
    Ok(Json(crate::integration_settings_snapshot::snapshot(
        &saved, true,
    )))
}

fn pairing_error(error: bosch_shc::BoschShcError) -> (StatusCode, String) {
    let status = match error {
        bosch_shc::BoschShcError::Authentication => StatusCode::UNAUTHORIZED,
        bosch_shc::BoschShcError::Rejected(_) | bosch_shc::BoschShcError::InvalidResponse(_) => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        bosch_shc::BoschShcError::NotFound => StatusCode::NOT_FOUND,
        _ => StatusCode::BAD_GATEWAY,
    };
    (status, error.to_string())
}

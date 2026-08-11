use crate::{
    AppState,
    integration_ingest::ingest_observations_with_metadata,
    integrations::samsung_tv::{self, SamsungTvAuthorizationInput, SamsungTvDeviceSummary},
};
use axum::{Json, extract::State, http::StatusCode};

pub(crate) async fn samsung_tv_devices(
    State(state): State<AppState>,
) -> Json<Vec<SamsungTvDeviceSummary>> {
    Json(state.samsung_tv.summaries().await)
}

pub(crate) async fn authorize_samsung_tv(
    State(state): State<AppState>,
    Json(input): Json<SamsungTvAuthorizationInput>,
) -> Result<Json<SamsungTvDeviceSummary>, (StatusCode, String)> {
    let config = state.config.load().samsung_tv.clone();
    if !config.enabled || input.address.trim().is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Samsung TV authorization request".into(),
        ));
    }
    let mut device = state.samsung_tv.device(input.address.trim()).await.ok_or((
        StatusCode::NOT_FOUND,
        "Samsung TV is not currently discovered".into(),
    ))?;
    let (token, apps) = samsung_tv::authorize(&config, &device)
        .await
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    state
        .samsung_tv
        .remember_token(
            samsung_tv::token_storage_path(&config.token_storage).map_err(internal_error)?,
            &device.id,
            token,
        )
        .await
        .map_err(internal_error)?;
    device.authorized = true;
    device.apps = apps;
    publish(&state, input.address.trim(), &device).await;
    state
        .samsung_tv
        .update_device(input.address.trim(), device.clone())
        .await;
    Ok(Json(summary(input.address.trim(), &device)))
}

pub(crate) async fn forget_samsung_tv_authorization(
    State(state): State<AppState>,
    Json(input): Json<SamsungTvAuthorizationInput>,
) -> Result<Json<SamsungTvDeviceSummary>, (StatusCode, String)> {
    let config = state.config.load().samsung_tv.clone();
    let mut device = state.samsung_tv.device(input.address.trim()).await.ok_or((
        StatusCode::NOT_FOUND,
        "Samsung TV is not currently discovered".into(),
    ))?;
    state
        .samsung_tv
        .forget_token(
            samsung_tv::token_storage_path(&config.token_storage).map_err(internal_error)?,
            &device.id,
        )
        .await
        .map_err(internal_error)?;
    device.authorized = false;
    device.apps.clear();
    publish(&state, input.address.trim(), &device).await;
    state
        .samsung_tv
        .update_device(input.address.trim(), device.clone())
        .await;
    Ok(Json(summary(input.address.trim(), &device)))
}

async fn publish(state: &AppState, address: &str, device: &samsung_tv::SamsungTvDevice) {
    ingest_observations_with_metadata(
        state,
        address,
        &device.name,
        "samsung_tv",
        None,
        Some("Samsung".into()),
        device.model.clone(),
        samsung_tv::observations(device),
    )
    .await;
}

fn summary(address: &str, device: &samsung_tv::SamsungTvDevice) -> SamsungTvDeviceSummary {
    SamsungTvDeviceSummary {
        address: address.into(),
        name: device.name.clone(),
        host: device.host.clone(),
        model: device.model.clone(),
        mac_address: device.mac.clone(),
        power_on: device.power_on,
        authorized: device.authorized,
        applications: device.apps.iter().map(|app| app.name.clone()).collect(),
    }
}

fn internal_error(error: anyhow::Error) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_exposes_operational_state_without_secrets() {
        let device = samsung_tv::SamsungTvDevice {
            id: "tv".into(),
            name: "TV".into(),
            host: "10.0.0.42".into(),
            port: 8002,
            mac: None,
            model: None,
            software_version: None,
            network_type: None,
            resolution: None,
            frame_tv: false,
            power_on: true,
            authorized: true,
            apps: vec![],
        };
        let value = serde_json::to_value(summary("samsung-tv:tv", &device)).expect("serialize");
        assert_eq!(value["authorized"], true);
        assert!(value.get("token").is_none());
    }
}

use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata,
    integrations::samsung_tv,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("samsung_tv") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device = state
        .samsung_tv
        .device(address)
        .await
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let config = state.config.load().samsung_tv.clone();
    let storage = samsung_tv::token_storage_path(&config.token_storage)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let token = state
        .samsung_tv
        .token(storage, &device.id)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Samsung TV token store unavailable");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let returned_token = samsung_tv::command(
        &config,
        &device,
        token.as_deref(),
        &target.capability.kind,
        value,
    )
    .await
    .map_err(|error| {
        tracing::warn!(%error, samsung_tv = %device.id, "Samsung TV command failed");
        StatusCode::BAD_GATEWAY
    })?;
    if let Some(returned_token) = returned_token.filter(|value| Some(value) != token.as_ref()) {
        state
            .samsung_tv
            .remember_token(storage, &device.id, returned_token)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    refresh_or_confirm_power_off(state, address, &config, device, value).await?;
    Ok(true)
}

async fn refresh_or_confirm_power_off(
    state: &AppState,
    address: &str,
    config: &crate::config::SamsungTvConfig,
    mut device: samsung_tv::SamsungTvDevice,
    commanded: &crate::domain::CapabilityValue,
) -> Result<(), StatusCode> {
    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
    let token = state
        .samsung_tv
        .token(
            samsung_tv::token_storage_path(&config.token_storage)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
            &device.id,
        )
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let snapshot = samsung_tv::observe(config, &device, token.as_deref()).await;
    let (snapshot, observations) = match snapshot {
        Ok((snapshot, _, observations)) => (snapshot, observations),
        Err(_) if commanded.boolean() == Some(false) => {
            device.power_on = false;
            let observations = samsung_tv::observations(&device);
            (device, observations)
        }
        Err(error) => {
            tracing::warn!(%error, samsung_tv = %device.id, "Samsung TV refresh failed");
            return Err(StatusCode::BAD_GATEWAY);
        }
    };
    ingest_observations_with_metadata(
        state,
        address,
        &snapshot.name,
        "samsung_tv",
        None,
        Some("Samsung".into()),
        snapshot.model.clone(),
        observations,
    )
    .await;
    state.samsung_tv.update_device(address, snapshot).await;
    Ok(())
}

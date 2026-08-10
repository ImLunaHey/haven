use crate::*;

pub(crate) async fn integration_controllers(
    State(s): State<AppState>,
) -> Json<Vec<IntegrationControllerStatus>> {
    let config = s.config.load();
    let bluetooth_enabled = config.bluetooth.enabled;
    drop(config);
    let zigbee = s.zigbee.status().await;
    let matter = s.matter.status().await;
    let homekit = s.homekit.status().await;
    let zwave = s.zwave.status().await;
    let bluetooth_status = s.bluetooth_status.read().await.clone();
    Json(vec![
        IntegrationControllerStatus {
            id: "zigbee".into(),
            name: "Native Zigbee".into(),
            enabled: zigbee.enabled,
            status: serde_json::to_value(&zigbee.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: zigbee.detail,
        },
        IntegrationControllerStatus {
            id: "matter".into(),
            name: "Matter controller".into(),
            enabled: matter.enabled,
            status: serde_json::to_value(&matter.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: matter.detail,
        },
        IntegrationControllerStatus {
            id: "homekit".into(),
            name: "HomeKit Controller".into(),
            enabled: homekit.enabled,
            status: serde_json::to_value(&homekit.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: homekit.detail,
        },
        IntegrationControllerStatus {
            id: "zwave".into(),
            name: "Z-Wave controller".into(),
            enabled: zwave.enabled,
            status: serde_json::to_value(&zwave.state)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: zwave.detail,
        },
        IntegrationControllerStatus {
            id: "bluetooth".into(),
            name: "Bluetooth / BTHome".into(),
            enabled: bluetooth_enabled,
            status: bluetooth_status,
            detail: "Direct local advertisements, including encrypted BTHome devices.".into(),
        },
    ])
}

fn integration_settings_snapshot(config: &Config, config_writable: bool) -> IntegrationSettings {
    IntegrationSettings {
        config_writable,
        zigbee: ZigbeeIntegrationSettings {
            enabled: config.zigbee.enabled,
            transport: config.zigbee.transport.clone(),
            channel: config.zigbee.channel,
        },
        bluetooth: BluetoothIntegrationSettings {
            enabled: config.bluetooth.enabled,
            adapter: config.bluetooth.adapter.clone(),
            active_scan: config.bluetooth.active_scan,
            encrypted_device_count: config.bluetooth.keys.len(),
            gatt_device_count: config.bluetooth.gatt_devices.len(),
        },
        matter: MatterIntegrationSettings {
            enabled: config.matter.enabled,
            production_attestation: !config.matter.allow_test_roots
                && !config.matter.paa_roots.trim().is_empty()
                && !config.matter.cd_roots.trim().is_empty(),
            allow_test_roots: config.matter.allow_test_roots,
            paa_roots: config.matter.paa_roots.clone(),
            cd_roots: config.matter.cd_roots.clone(),
            paa_roots_configured: !config.matter.paa_roots.trim().is_empty(),
            cd_roots_configured: !config.matter.cd_roots.trim().is_empty(),
            thread_credentials_configured: !config.matter.thread_dataset_hex.trim().is_empty(),
            wifi_credentials_configured: !config.matter.wifi_ssid.trim().is_empty(),
        },
        homekit: HomeKitIntegrationSettings {
            enabled: config.homekit.enabled,
            pairing_storage: config.homekit.pairing_storage.clone(),
        },
        zwave: ZWaveIntegrationSettings {
            enabled: config.zwave.enabled,
            serial_port: config.zwave.serial_port.clone(),
            driver_script: config.zwave.driver_script.clone(),
            cache_dir: config.zwave.cache_dir.clone(),
            security_keys_configured: zwave_keys_configured(&config.zwave),
        },
    }
}

fn zwave_keys_configured(config: &config::ZWaveConfig) -> bool {
    [
        &config.s2_access_control_key,
        &config.s2_authenticated_key,
        &config.s2_unauthenticated_key,
        &config.s0_legacy_key,
        &config.s2_lr_access_control_key,
        &config.s2_lr_authenticated_key,
    ]
    .into_iter()
    .all(|key| hex::decode(key).is_ok_and(|bytes| bytes.len() == 16))
}

pub(crate) async fn integration_settings(
    State(state): State<AppState>,
) -> Json<IntegrationSettings> {
    let config = state.config.load();
    Json(integration_settings_snapshot(
        &config,
        state.config_path.is_some(),
    ))
}

pub(crate) async fn update_integration_settings(
    State(state): State<AppState>,
    Json(input): Json<UpdateIntegrationSettingsInput>,
) -> Result<Json<IntegrationSettings>, (StatusCode, String)> {
    let _guard = state.config_write_lock.lock().await;
    let path = state.config_path.as_ref().cloned().ok_or_else(|| {
        (
            StatusCode::CONFLICT,
            "Haven was started without a config file; create haven.toml before changing integrations."
                .into(),
        )
    })?;
    let mut next = (*state.config.load_full()).clone();
    match input {
        UpdateIntegrationSettingsInput::Zigbee {
            enabled,
            transport,
            channel,
        } => {
            next.zigbee.enabled = enabled;
            next.zigbee.transport = transport.trim().to_owned();
            next.zigbee.channel = channel;
        }
        UpdateIntegrationSettingsInput::Bluetooth {
            enabled,
            adapter,
            active_scan,
        } => {
            next.bluetooth.enabled = enabled;
            next.bluetooth.adapter = adapter.trim().to_owned();
            next.bluetooth.active_scan = active_scan;
        }
        UpdateIntegrationSettingsInput::Matter {
            enabled,
            allow_test_roots,
            paa_roots,
            cd_roots,
            thread_dataset_hex,
            wifi_ssid,
            wifi_password,
        } => {
            next.matter.enabled = enabled;
            next.matter.allow_test_roots = allow_test_roots;
            if let Some(value) = paa_roots {
                next.matter.paa_roots = value.trim().to_owned();
            }
            if let Some(value) = cd_roots {
                next.matter.cd_roots = value.trim().to_owned();
            }
            if let Some(value) = thread_dataset_hex {
                next.matter.thread_dataset_hex = value.trim().to_owned();
            }
            if let Some(value) = wifi_ssid {
                next.matter.wifi_ssid = value.trim().to_owned();
            }
            if let Some(value) = wifi_password {
                next.matter.wifi_password = value;
            }
        }
        UpdateIntegrationSettingsInput::Homekit {
            enabled,
            pairing_storage,
        } => {
            next.homekit.enabled = enabled;
            next.homekit.pairing_storage = pairing_storage.trim().to_owned();
        }
        UpdateIntegrationSettingsInput::Zwave {
            enabled,
            serial_port,
            driver_script,
            cache_dir,
        } => {
            next.zwave.enabled = enabled;
            next.zwave.serial_port = serial_port.trim().to_owned();
            next.zwave.driver_script = driver_script.trim().to_owned();
            next.zwave.cache_dir = cache_dir.trim().to_owned();
            if enabled && !zwave_keys_configured(&next.zwave) {
                next.zwave.s2_access_control_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_unauthenticated_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s0_legacy_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_lr_access_control_key = hex::encode(rand::random::<[u8; 16]>());
                next.zwave.s2_lr_authenticated_key = hex::encode(rand::random::<[u8; 16]>());
            }
        }
    }
    let save_path = path.clone();
    let saved = tokio::task::spawn_blocking(move || {
        next.save_path(&save_path)?;
        Ok::<Config, anyhow::Error>(next)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;
    state.config.store(Arc::new(saved.clone()));
    tracing::info!(path = %path.display(), "integration configuration updated");
    Ok(Json(integration_settings_snapshot(&saved, true)))
}

pub(crate) async fn matter_commissioning_status(
    State(state): State<AppState>,
) -> Json<MatterCommissioningStatus> {
    Json(state.matter.status().await)
}

pub(crate) async fn homekit_status(State(state): State<AppState>) -> Json<HomeKitControllerStatus> {
    Json(state.homekit.status().await)
}

pub(crate) async fn discover_homekit(
    State(state): State<AppState>,
) -> Result<Json<HomeKitControllerStatus>, (StatusCode, String)> {
    state
        .homekit
        .discover()
        .await
        .map(Json)
        .map_err(homekit_api_error)
}

pub(crate) async fn pair_homekit(
    State(state): State<AppState>,
    Json(input): Json<HomeKitPairInput>,
) -> Result<Json<HomeKitControllerStatus>, (StatusCode, String)> {
    state
        .homekit
        .pair(input)
        .await
        .map(Json)
        .map_err(homekit_api_error)
}

fn homekit_api_error(error: homekit::HomeKitError) -> (StatusCode, String) {
    let status = match error {
        homekit::HomeKitError::InvalidSetupCode => StatusCode::UNPROCESSABLE_ENTITY,
        homekit::HomeKitError::AccessoryNotFound => StatusCode::NOT_FOUND,
        homekit::HomeKitError::ControllerUnavailable => StatusCode::SERVICE_UNAVAILABLE,
        homekit::HomeKitError::Protocol(_) | homekit::HomeKitError::UnsupportedCommand => {
            StatusCode::BAD_GATEWAY
        }
    };
    (status, error.to_string())
}

pub(crate) async fn zwave_status(State(state): State<AppState>) -> Json<ZWaveControllerStatus> {
    Json(state.zwave.status().await)
}

pub(crate) async fn zwave_operation(
    State(state): State<AppState>,
    Json(input): Json<ZWaveOperationInput>,
) -> Result<Json<ZWaveControllerStatus>, (StatusCode, String)> {
    state
        .zwave
        .operate(input)
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

pub(crate) async fn zwave_backup_status(State(state): State<AppState>) -> Json<ZWaveBackupStatus> {
    Json(state.zwave.backup_status().await)
}

pub(crate) async fn create_zwave_backup(
    State(state): State<AppState>,
) -> Result<Json<ZWaveBackupStatus>, (StatusCode, String)> {
    state
        .zwave
        .create_backup()
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

pub(crate) async fn export_zwave_backup(
    State(state): State<AppState>,
) -> Result<Json<ZWaveNetworkBackup>, (StatusCode, String)> {
    state
        .zwave
        .export_backup()
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

pub(crate) async fn restore_zwave_backup(
    State(state): State<AppState>,
    Json(input): Json<RestoreZWaveNetworkInput>,
) -> Result<Json<ZWaveControllerStatus>, (StatusCode, String)> {
    state
        .zwave
        .restore_backup(input)
        .await
        .map(Json)
        .map_err(zwave_api_error)
}

fn zwave_api_error(error: zwave::ZWaveError) -> (StatusCode, String) {
    let status = match error {
        zwave::ZWaveError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        zwave::ZWaveError::InvalidInput(_) => StatusCode::UNPROCESSABLE_ENTITY,
        zwave::ZWaveError::Driver(_) => StatusCode::BAD_GATEWAY,
        zwave::ZWaveError::Backup(_) => StatusCode::CONFLICT,
    };
    (status, error.to_string())
}

pub(crate) async fn commission_matter_device(
    State(state): State<AppState>,
    Json(input): Json<MatterCommissionInput>,
) -> Result<Json<MatterCommissioningStatus>, (StatusCode, String)> {
    let status = state.matter.commission(input).await.map_err(|error| {
        let code = match error {
            matter::MatterServiceError::InvalidInput
            | matter::MatterServiceError::ThreadCredentialsMissing
            | matter::MatterServiceError::WifiCredentialsMissing => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            matter::MatterServiceError::ControllerUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            matter::MatterServiceError::Commissioning(_)
            | matter::MatterServiceError::Command(_)
            | matter::MatterServiceError::UnsupportedCommand => StatusCode::BAD_GATEWAY,
        };
        (code, error.to_string())
    })?;
    let _ = state.tx.send(RealtimeEvent::MatterChanged);
    Ok(Json(status))
}

pub(crate) async fn zigbee_commissioning_status(
    State(state): State<AppState>,
) -> Json<ZigbeeCommissioningStatus> {
    Json(state.zigbee.status().await)
}

pub(crate) async fn zigbee_diagnostics(State(state): State<AppState>) -> Json<ZigbeeDiagnostics> {
    Json(state.zigbee.diagnostics().await)
}

pub(crate) async fn start_zigbee_commissioning(
    State(state): State<AppState>,
    Json(input): Json<StartZigbeeCommissioningInput>,
) -> Result<Json<ZigbeeCommissioningStatus>, StatusCode> {
    state
        .zigbee
        .start_commissioning(input.duration_seconds)
        .await
        .map(Json)
        .map_err(|error| match error {
            zigbee::StartCommissioningError::InvalidDuration => StatusCode::UNPROCESSABLE_ENTITY,
            zigbee::StartCommissioningError::ControllerUnavailable => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            zigbee::StartCommissioningError::Coordinator(_) => StatusCode::BAD_GATEWAY,
        })
}

pub(crate) async fn stop_zigbee_commissioning(
    State(state): State<AppState>,
) -> Result<Json<ZigbeeCommissioningStatus>, StatusCode> {
    state
        .zigbee
        .stop_commissioning()
        .await
        .map(Json)
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

pub(crate) async fn create_zigbee_network(
    State(s): State<AppState>,
    Json(input): Json<CreateZigbeeNetworkInput>,
) -> Result<Json<ZigbeeCommissioningStatus>, (StatusCode, String)> {
    s.zigbee
        .create_network(&input.confirmation)
        .await
        .map(Json)
        .map_err(|error| {
            let status = match error {
                zigbee::CreateNetworkError::ConfirmationRequired => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                zigbee::CreateNetworkError::Disabled => StatusCode::SERVICE_UNAVAILABLE,
                zigbee::CreateNetworkError::ControllerNotFailed => StatusCode::CONFLICT,
                zigbee::CreateNetworkError::Backup(_) => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, error.to_string())
        })
}

pub(crate) async fn zigbee_backup_status(
    State(state): State<AppState>,
) -> Json<ZigbeeBackupStatus> {
    Json(state.zigbee.backup_status().await)
}

pub(crate) async fn export_zigbee_backup(State(state): State<AppState>) -> Response {
    let backup = match state.zigbee.export_backup().await {
        Ok(backup) => backup,
        Err(error) => {
            return (StatusCode::NOT_FOUND, error.to_string()).into_response();
        }
    };
    let body = match serde_json::to_vec_pretty(&backup) {
        Ok(body) => body,
        Err(error) => {
            tracing::error!(%error, "could not serialize Zigbee network backup");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=haven-zigbee-network.json"),
    );
    response
}

pub(crate) async fn restore_zigbee_network(
    State(state): State<AppState>,
    Json(input): Json<RestoreZigbeeNetworkInput>,
) -> Result<Json<ZigbeeCommissioningStatus>, (StatusCode, String)> {
    state
        .zigbee
        .restore_network(input)
        .await
        .map(Json)
        .map_err(|error| {
            let status = match error {
                zigbee::RestoreNetworkError::ConfirmationRequired
                | zigbee::RestoreNetworkError::InvalidBackup(_) => StatusCode::UNPROCESSABLE_ENTITY,
                zigbee::RestoreNetworkError::Disabled => StatusCode::SERVICE_UNAVAILABLE,
                zigbee::RestoreNetworkError::Busy => StatusCode::CONFLICT,
                zigbee::RestoreNetworkError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, error.to_string())
        })
}

pub(crate) async fn zigbee_ota_status(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
) -> Result<Json<ZigbeeOtaStatus>, StatusCode> {
    let address = zigbee_device_address(&state, device_id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(state.zigbee.ota_status(&address).await))
}

pub(crate) async fn start_zigbee_ota(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
    request: Request,
) -> Result<Json<ZigbeeOtaStatus>, (StatusCode, String)> {
    let address = zigbee_device_address(&state, device_id).await.ok_or((
        StatusCode::NOT_FOUND,
        "native Zigbee device not found".into(),
    ))?;
    let bytes = to_bytes(request.into_body(), 64 * 1024 * 1024)
        .await
        .map_err(|error| (StatusCode::PAYLOAD_TOO_LARGE, error.to_string()))?;
    state
        .zigbee
        .schedule_ota(&address, bytes.to_vec())
        .await
        .map(Json)
        .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error))
}

pub(crate) async fn cancel_zigbee_ota(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
) -> Result<Json<ZigbeeOtaStatus>, (StatusCode, String)> {
    let address = zigbee_device_address(&state, device_id).await.ok_or((
        StatusCode::NOT_FOUND,
        "native Zigbee device not found".into(),
    ))?;
    state
        .zigbee
        .cancel_ota(&address)
        .await
        .map(Json)
        .map_err(|error| (StatusCode::CONFLICT, error))
}

pub(crate) async fn zigbee_device_address(state: &AppState, device_id: Uuid) -> Option<String> {
    state
        .home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .find(|device| {
            device.id == device_id && device.metadata.protocol.as_deref() == Some("zigbee")
        })
        .and_then(|device| device.metadata.address.clone())
}

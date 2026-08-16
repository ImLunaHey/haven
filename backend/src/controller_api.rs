use crate::matter::{MatterCommissionInput, MatterCommissionableNode, MatterCommissioningStatus};
use crate::*;

mod psn;
pub(crate) use psn::overview as psn_overview;

pub(crate) async fn integration_controllers(
    State(s): State<AppState>,
) -> Json<Vec<IntegrationControllerStatus>> {
    let lan_statuses = crate::controller_status_lan::statuses(&s).await;
    let thread_status = crate::controller_status_thread::status(&s).await;
    let config = s.config.load();
    let bluetooth_enabled = config.bluetooth.enabled;
    let shelly_enabled = config.shelly.enabled;
    let shelly_devices = config.shelly.devices.len();
    let tasmota_enabled = config.tasmota.enabled;
    let tasmota_devices = config.tasmota.devices.len();
    let esphome_enabled = config.esphome.enabled;
    let esphome_devices = config.esphome.devices.len();
    let wled_enabled = config.wled.enabled;
    let wled_devices = config.wled.devices.len();
    let hue_enabled = config.hue.enabled;
    let hue_bridges = config.hue.bridges.len();
    let wiz_enabled = config.wiz.enabled;
    let wiz_devices = config.wiz.devices.len();
    let snmp_enabled = config.snmp.enabled;
    let snmp_devices = config.snmp.devices.len();
    drop(config);
    let zigbee = s.zigbee.status().await;
    let matter = s.matter.status().await;
    let homekit = s.homekit.status().await;
    let zwave = s.zwave.status().await;
    let bluetooth_status = s.bluetooth_status.read().await.clone();
    let shelly_status = s.shelly_status.read().await.clone();
    let tasmota_status = s.tasmota_status.read().await.clone();
    let esphome_status = s.esphome_status.read().await.clone();
    let wled_status = s.wled_status.read().await.clone();
    let hue_status = s.hue_status.read().await.clone();
    let wiz_status = s.wiz_status.read().await.clone();
    let snmp_status = s.snmp_status.read().await.clone();
    let mut statuses = vec![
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
        IntegrationControllerStatus {
            id: "shelly".into(),
            name: "Shelly RPC".into(),
            enabled: shelly_enabled,
            status: shelly_status,
            detail: format!("{shelly_devices} local Shelly device(s) configured."),
        },
        IntegrationControllerStatus {
            id: "tasmota".into(),
            name: "Tasmota HTTP".into(),
            enabled: tasmota_enabled,
            status: tasmota_status,
            detail: format!("{tasmota_devices} local Tasmota device(s) configured."),
        },
        IntegrationControllerStatus {
            id: "esphome".into(),
            name: "ESPHome Native API".into(),
            enabled: esphome_enabled,
            status: esphome_status,
            detail: format!("{esphome_devices} direct ESPHome node(s) configured."),
        },
        IntegrationControllerStatus {
            id: "wled".into(),
            name: "WLED JSON API".into(),
            enabled: wled_enabled,
            status: wled_status,
            detail: format!("{wled_devices} local WLED controller(s) configured."),
        },
        IntegrationControllerStatus {
            id: "hue".into(),
            name: "Philips Hue Bridge".into(),
            enabled: hue_enabled,
            status: hue_status,
            detail: format!("{hue_bridges} native Hue bridge(s) configured."),
        },
        IntegrationControllerStatus {
            id: "wiz".into(),
            name: "WiZ Local UDP".into(),
            enabled: wiz_enabled,
            status: wiz_status,
            detail: format!("{wiz_devices} direct WiZ light(s) configured."),
        },
        IntegrationControllerStatus {
            id: "snmp".into(),
            name: "SNMP".into(),
            enabled: snmp_enabled,
            status: snmp_status,
            detail: format!("{snmp_devices} local SNMP agent(s) configured."),
        },
    ];
    statuses.extend(lan_statuses);
    statuses.push(crate::controller_status_gdacs::status(&s).await);
    statuses.push(crate::controller_status_github::status(&s).await);
    statuses.push(crate::controller_status_smartthings::status(&s).await);
    statuses.push(crate::controller_status_switchbot::status(&s).await);
    statuses.push(crate::controller_status_tahoma::status(&s).await);
    statuses.push(crate::controller_status_flo::status(&s).await);
    statuses.push(crate::controller_status_doorbird::status(&s).await);
    statuses.extend(crate::controller_status_tuya_cloud::statuses(&s).await);
    statuses.push(crate::controller_status_tp_link::status(&s).await);
    statuses.push(crate::controller_status_reolink::status(&s).await);
    statuses.push(crate::controller_status_roborock::status(&s).await);
    statuses.push(crate::controller_status_ring::status(&s).await);
    statuses.push(crate::controller_status_nest::status(&s).await);
    statuses.push(crate::controller_status_netatmo::status(&s).await);
    statuses.push(crate::controller_status_nuki::status(&s).await);
    statuses.push(crate::controller_status_bosch_shc::status(&s).await);
    statuses.push(
        crate::controller_status_yalexs::status(&s, crate::integrations::yalexs::Brand::August)
            .await,
    );
    statuses.push(
        crate::controller_status_yalexs::status(&s, crate::integrations::yalexs::Brand::Yale).await,
    );
    statuses.push(psn::status(&s).await);
    statuses.push(thread_status);
    statuses.push(crate::controller_status_usgs_earthquakes::status(&s).await);
    Json(statuses)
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
    let status = state
        .matter
        .commission(input)
        .await
        .map_err(matter_api_error)?;
    let _ = state.tx.send(RealtimeEvent::MatterChanged);
    Ok(Json(status))
}

pub(crate) async fn discover_matter_devices(
    State(state): State<AppState>,
) -> Result<Json<Vec<MatterCommissionableNode>>, (StatusCode, String)> {
    state
        .matter
        .discover()
        .await
        .map(Json)
        .map_err(matter_api_error)
}

fn matter_api_error(error: matter::MatterServiceError) -> (StatusCode, String) {
    let code = match error {
        matter::MatterServiceError::InvalidInput
        | matter::MatterServiceError::ThreadCredentialsMissing
        | matter::MatterServiceError::WifiCredentialsMissing => StatusCode::UNPROCESSABLE_ENTITY,
        matter::MatterServiceError::ControllerUnavailable => StatusCode::SERVICE_UNAVAILABLE,
        matter::MatterServiceError::Commissioning(_)
        | matter::MatterServiceError::Discovery(_)
        | matter::MatterServiceError::Command(_)
        | matter::MatterServiceError::UnsupportedCommand => StatusCode::BAD_GATEWAY,
    };
    (code, error.to_string())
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

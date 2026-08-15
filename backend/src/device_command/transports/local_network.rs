use crate::*;
use serde_json::Value;

use super::CapabilityCommandTarget;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    match target.protocol.as_deref() {
        Some("bluetooth_gatt") => write_bluetooth(state, target, value).await?,
        Some("wake_on_lan") if target.capability.kind == CapabilityKind::Wake => {
            wake(state, target, value).await?
        }
        Some("rest") => command_rest(state, target, value).await?,
        Some("smartthings") => command_smartthings(state, target, value).await?,
        Some("switchbot") => command_switchbot(state, target, value).await?,
        Some("tahoma") => command_tahoma(state, target, value).await?,
        Some("flo") => command_flo(state, target, value).await?,
        Some("doorbird") => command_doorbird(state, target, value).await?,
        Some("tuya" | "smart_life") => command_tuya_cloud(state, target, value).await?,
        Some("tp_link") => command_tp_link(state, target, value).await?,
        Some("reolink") => command_reolink(state, target, value).await?,
        Some("roborock") => command_roborock(state, target, value).await?,
        Some("ring") => command_ring(state, target, value).await?,
        Some("nest") => command_nest(state, target, value).await?,
        Some("august" | "yale") => command_yalexs(state, target, value).await?,
        Some("netatmo") => command_netatmo(state, target, value).await?,
        _ => return Ok(false),
    }
    Ok(true)
}

async fn command_netatmo(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let id = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("netatmo:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let mut config = state.config.load().netatmo.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = crate::netatmo_runtime::devices(state)
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let home_id = device
        .home_id
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let client = integrations::netatmo::Client::new(config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if config.expires_at <= chrono::Utc::now().timestamp() + 120 {
        config = crate::netatmo_runtime::refresh(state, &client)
            .await
            .map_err(map_netatmo_error)?;
    }
    match target.capability.kind {
        CapabilityKind::TargetTemperature => {
            client
                .set_room(
                    &config,
                    home_id,
                    id,
                    "manual",
                    Some(value.number().ok_or(StatusCode::UNPROCESSABLE_ENTITY)?),
                )
                .await
        }
        CapabilityKind::ClimatePreset => {
            let CapabilityValue::Text(mode) = value else {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            };
            if !matches!(
                mode.as_str(),
                "schedule" | "away" | "hg" | "manual" | "home" | "off" | "max"
            ) {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
            if device.family == integrations::netatmo::DeviceFamily::Home {
                client.set_home_mode(&config, home_id, mode).await
            } else {
                client.set_room(&config, home_id, id, mode, None).await
            }
        }
        CapabilityKind::Enumeration
            if target
                .capability
                .options
                .iter()
                .any(|option| option == "auto") =>
        {
            let CapabilityValue::Text(mode) = value else {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            };
            if !matches!(mode.as_str(), "auto" | "on" | "off") {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
            client
                .set_module_value(
                    &config,
                    home_id,
                    id,
                    "floodlight",
                    Value::String(mode.clone()),
                )
                .await
        }
        CapabilityKind::GenericBoolean => {
            client
                .set_module_value(
                    &config,
                    home_id,
                    id,
                    "monitoring",
                    Value::String(
                        if value.boolean().ok_or(StatusCode::UNPROCESSABLE_ENTITY)? {
                            "on"
                        } else {
                            "off"
                        }
                        .into(),
                    ),
                )
                .await
        }
        CapabilityKind::Switch => {
            client
                .set_module_value(
                    &config,
                    home_id,
                    id,
                    "on",
                    Value::Bool(value.boolean().ok_or(StatusCode::UNPROCESSABLE_ENTITY)?),
                )
                .await
        }
        CapabilityKind::Brightness => {
            client
                .set_module_value(
                    &config,
                    home_id,
                    id,
                    "brightness",
                    serde_json::json!(value.number().ok_or(StatusCode::UNPROCESSABLE_ENTITY)?),
                )
                .await
        }
        _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
    }
    .map_err(map_netatmo_error)
}

fn map_netatmo_error(error: integrations::netatmo::Error) -> StatusCode {
    tracing::warn!(%error, "Netatmo command failed");
    match error {
        integrations::netatmo::Error::Authentication => StatusCode::UNAUTHORIZED,
        integrations::netatmo::Error::Forbidden => StatusCode::FORBIDDEN,
        integrations::netatmo::Error::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::BAD_GATEWAY,
    }
}

async fn command_yalexs(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let protocol = target
        .protocol
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let brand = if protocol == "august" {
        integrations::yalexs::Brand::August
    } else {
        integrations::yalexs::Brand::Yale
    };
    let prefix = format!("{protocol}:");
    let id = target
        .address
        .as_deref()
        .and_then(|value| value.strip_prefix(&prefix))
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    if target.capability.kind != CapabilityKind::Lock {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let locked = value.boolean().ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let mut config = if brand == integrations::yalexs::Brand::August {
        state.config.load().august.clone()
    } else {
        state.config.load().yale.clone()
    };
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = crate::yalexs_runtime::devices(state, brand)
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if !device.writable {
        return Err(StatusCode::FORBIDDEN);
    }
    let client = integrations::yalexs::Client::new(brand, config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if config.expires_at <= chrono::Utc::now().timestamp() + 120 {
        config = crate::yalexs_runtime::refresh(state, brand, &client)
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
    }
    client
        .set_lock(&config, id, locked)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device_id = id, "access lock command failed");
            match error {
                integrations::yalexs::Error::Authentication => StatusCode::UNAUTHORIZED,
                integrations::yalexs::Error::Forbidden => StatusCode::FORBIDDEN,
                integrations::yalexs::Error::RateLimited => StatusCode::TOO_MANY_REQUESTS,
                _ => StatusCode::BAD_GATEWAY,
            }
        })?;
    Ok(())
}

async fn command_nest(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let id = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("nest:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let mut config = state.config.load().nest.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .nest_devices
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let command = integrations::nest::command(&device, &target.capability.kind, value)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let client = integrations::nest::Client::new(config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if config.expires_at <= chrono::Utc::now().timestamp() + 120 {
        config = crate::nest_runtime::refresh_token(state, &client)
            .await
            .map_err(map_nest_error)?;
    }
    client
        .command(&config, &device.name, &command)
        .await
        .map_err(map_nest_error)
}

fn map_nest_error(error: integrations::nest::NestError) -> StatusCode {
    match error {
        integrations::nest::NestError::Authentication => StatusCode::UNAUTHORIZED,
        integrations::nest::NestError::Forbidden => StatusCode::FORBIDDEN,
        integrations::nest::NestError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        integrations::nest::NestError::InvalidResponse(_) => StatusCode::UNPROCESSABLE_ENTITY,
        _ => StatusCode::BAD_GATEWAY,
    }
}

async fn command_doorbird(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let identity = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("doorbird:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().doorbird.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .doorbird_devices
        .read()
        .await
        .get(identity)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let relay = integrations::doorbird::relay_command(
        &device,
        &target.capability.name,
        &target.capability.kind,
        value,
    )
    .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let target_config = config
        .devices
        .iter()
        .find(|target| target.id == device.config_id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = integrations::doorbird::Client::new(target_config, config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    client.energize_relay(&relay).await.map_err(|error| {
        tracing::warn!(%error, identity, relay, "DoorBird protected relay command failed");
        match error {
            integrations::doorbird::DoorBirdError::Authentication => StatusCode::UNAUTHORIZED,
            _ => StatusCode::BAD_GATEWAY,
        }
    })
}

async fn command_flo(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let device_id = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("flo:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().flo.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let mut device = state
        .flo_devices
        .read()
        .await
        .get(device_id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let open = integrations::flo::command_target(&device, &target.capability.kind, value)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let client = state
        .flo_client
        .read()
        .await
        .clone()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let raw = client
        .set_valve(&config, device_id, open)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device_id, "Flo valve command failed");
            match error {
                integrations::flo::FloError::Authentication => StatusCode::UNAUTHORIZED,
                integrations::flo::FloError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
                _ => StatusCode::BAD_GATEWAY,
            }
        })?;
    device.raw = raw;
    state
        .flo_devices
        .write()
        .await
        .insert(device_id.into(), device.clone());
    crate::flo_runtime::ingest_confirmed_device(state, &device).await;
    Ok(())
}

async fn command_tahoma(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let device_url = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("tahoma:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().tahoma.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .tahoma_devices
        .read()
        .await
        .get(device_url)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let command = integrations::tahoma::command(&device, &target.capability.kind, value)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let client = integrations::tahoma::Client::new(&config).map_err(|_| StatusCode::BAD_GATEWAY)?;
    client
        .send_command(device_url, &command.name, command.parameters)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device_url, "TaHoma capability command failed");
            match error {
                integrations::tahoma::TahomaError::Authentication => StatusCode::UNAUTHORIZED,
                integrations::tahoma::TahomaError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
                _ => StatusCode::BAD_GATEWAY,
            }
        })
}

async fn command_switchbot(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let device_id = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("switchbot:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().switchbot.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .switchbot_devices
        .read()
        .await
        .get(device_id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let command =
        integrations::switchbot::command(&device.device_type, &target.capability.kind, value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let client = integrations::switchbot::Client::new(config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    client
        .send_command(&config, device_id, command.name, command.parameter)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device_id, "SwitchBot capability command failed");
            match error {
                integrations::switchbot::SwitchBotError::Authentication => StatusCode::UNAUTHORIZED,
                integrations::switchbot::SwitchBotError::RateLimited => {
                    StatusCode::TOO_MANY_REQUESTS
                }
                integrations::switchbot::SwitchBotError::Offline => StatusCode::SERVICE_UNAVAILABLE,
                integrations::switchbot::SwitchBotError::UnsupportedCommand => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                _ => StatusCode::BAD_GATEWAY,
            }
        })
}

async fn command_ring(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let id = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("ring:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().ring.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .ring_devices
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let command = integrations::ring::command(
        &device.family,
        &target.capability.kind,
        &target.capability.name,
        value,
    )
    .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let client = integrations::ring::Client::new(config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    client
        .command(&config, id, &device.family, command)
        .await
        .map_err(|error| {
            tracing::warn!(%error, device_id = id, "Ring capability command failed");
            match error {
                integrations::ring::RingError::Authentication => StatusCode::UNAUTHORIZED,
                integrations::ring::RingError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
                integrations::ring::RingError::UnsupportedCommand => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                _ => StatusCode::BAD_GATEWAY,
            }
        })
}

async fn command_roborock(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    if target.capability.kind != CapabilityKind::VacuumCommand {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let id = address
        .strip_prefix("roborock:")
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let method =
        integrations::roborock::command_method(value).ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().roborock.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .roborock_devices
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = integrations::roborock::MqttClient::new(&config)
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    client.request(&device, method).await.map_err(|error| {
        tracing::warn!(%error, device_id = id, method, "Roborock capability command failed");
        match error {
            integrations::roborock::RoborockError::Authentication => StatusCode::UNAUTHORIZED,
            integrations::roborock::RoborockError::UnsupportedDeviceProtocol => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            _ => StatusCode::BAD_GATEWAY,
        }
    })?;
    Ok(())
}

async fn command_reolink(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let channel_target = state
        .reolink_targets
        .read()
        .await
        .get(address)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let config = state.config.load().reolink.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let host = config
        .cameras
        .iter()
        .find(|host| host.id.eq_ignore_ascii_case(&channel_target.host_id))
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = integrations::reolink::Client::new(host, config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    client
        .set_capability(
            channel_target.channel,
            &target.capability.kind,
            &target.capability.name,
            value,
            &target.capability.options,
        )
        .await
        .map_err(|error| {
            tracing::warn!(%error, host_id = %channel_target.host_id, channel = channel_target.channel, "Reolink capability command failed");
            match error {
                integrations::reolink::ReolinkError::Authentication => StatusCode::UNAUTHORIZED,
                integrations::reolink::ReolinkError::UnsupportedCommand => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                _ => StatusCode::BAD_GATEWAY,
            }
        })
}

async fn command_tp_link(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let id = address
        .strip_prefix("tp_link:")
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().tp_link.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = config
        .devices
        .iter()
        .find(|device| device.id.eq_ignore_ascii_case(id))
        .ok_or(StatusCode::NOT_FOUND)?;
    integrations::tp_link::command(
        device,
        config.timeout_seconds,
        &target.capability.kind,
        &target.capability.name,
        value,
    )
    .await
    .map_err(|error| {
        tracing::warn!(%error, device_id = id, "TP-Link capability command failed");
        match error {
            integrations::tp_link::TpLinkError::Authentication => StatusCode::UNAUTHORIZED,
            integrations::tp_link::TpLinkError::UnsupportedCommand => {
                StatusCode::UNPROCESSABLE_ENTITY
            }
            _ => StatusCode::BAD_GATEWAY,
        }
    })
}

async fn command_tuya_cloud(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let protocol = target
        .protocol
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device_id = address
        .strip_prefix(&format!("{protocol}:"))
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = {
        let config = state.config.load();
        match protocol {
            "tuya" => config.tuya.clone(),
            "smart_life" => config.smart_life.clone(),
            _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
        }
    };
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let client = integrations::tuya_cloud::Client::new(&config)
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    client
        .command(
            device_id,
            &target.capability.kind,
            &target.capability.name,
            value,
        )
        .await
        .map_err(|error| {
            tracing::warn!(%error, device_id, protocol, "Tuya cloud capability command failed");
            match error {
                integrations::tuya_cloud::TuyaCloudError::Authentication
                | integrations::tuya_cloud::TuyaCloudError::Forbidden => StatusCode::UNAUTHORIZED,
                integrations::tuya_cloud::TuyaCloudError::RateLimited => {
                    StatusCode::TOO_MANY_REQUESTS
                }
                _ => StatusCode::BAD_GATEWAY,
            }
        })
}

async fn command_smartthings(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device_id = address
        .strip_prefix("smartthings:")
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let command =
        integrations::smartthings::command(&target.capability.kind, &target.capability.name, value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().smartthings.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let client =
        integrations::smartthings::Client::new(&config.access_token, config.timeout_seconds)
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    client
        .command(
            device_id,
            &command.component,
            command.capability,
            command.command,
            (!command.arguments.is_empty()).then_some(command.arguments.as_slice()),
        )
        .await
        .map_err(|error| {
            tracing::warn!(%error, device_id, "SmartThings capability command failed");
            match error {
                integrations::smartthings::SmartThingsError::Authentication
                | integrations::smartthings::SmartThingsError::Forbidden => {
                    StatusCode::UNAUTHORIZED
                }
                integrations::smartthings::SmartThingsError::RateLimited => {
                    StatusCode::TOO_MANY_REQUESTS
                }
                _ => StatusCode::BAD_GATEWAY,
            }
        })
}

async fn write_bluetooth(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let key = bluetooth_gatt_command_key(address, &target.capability.kind);
    let write_target = state
        .bluetooth_gatt_commands
        .read()
        .await
        .get(&key)
        .cloned()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let bytes = encode_bluetooth_gatt_value(value, &write_target.codec)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let write_type = if write_target
        .characteristic
        .properties
        .contains(CharPropFlags::WRITE)
    {
        WriteType::WithResponse
    } else {
        WriteType::WithoutResponse
    };
    write_target
        .peripheral
        .write(&write_target.characteristic, &bytes, write_type)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Bluetooth GATT command failed");
            StatusCode::BAD_GATEWAY
        })
}

async fn wake(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    if value != &CapabilityValue::Text("press".into()) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let config = state.config.load().wake_on_lan.clone();
    let wake_target = config
        .targets
        .iter()
        .find(|candidate| integrations::wake_on_lan::device_address(&candidate.mac) == address)
        .ok_or(StatusCode::NOT_FOUND)?;
    integrations::wake_on_lan::wake(wake_target)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Wake-on-LAN command failed");
            StatusCode::BAD_GATEWAY
        })
}

async fn command_rest(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let rest = state.config.load().rest.clone();
    let resource = rest
        .resources
        .iter()
        .find(|resource| integrations::rest::address(&resource.id) == address)
        .ok_or(StatusCode::NOT_FOUND)?;
    integrations::rest::command(
        resource,
        &target.capability.kind,
        value,
        rest.timeout_seconds,
    )
    .await
    .map_err(|error| {
        tracing::warn!(%error, "REST capability command failed");
        StatusCode::BAD_GATEWAY
    })
}

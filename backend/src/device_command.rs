use crate::{
    state_engine::{apply_event, persist_device_timeline},
    *,
};

pub(crate) async fn command(
    State(s): State<AppState>,
    Path((id, cap)): Path<(Uuid, Uuid)>,
    Json(cmd): Json<Command>,
) -> Result<axum::response::Response, StatusCode> {
    dispatch_capability_command(&s, id, cap, cmd.value, "api")
        .await
        .map(|event| match event {
            Some(event) => Json(event).into_response(),
            None => (
                StatusCode::ACCEPTED,
                Json(serde_json::json!({"status":"sent"})),
            )
                .into_response(),
        })
}

pub(crate) async fn dispatch_capability_command(
    s: &AppState,
    id: Uuid,
    cap: Uuid,
    value: CapabilityValue,
    source: &str,
) -> Result<Option<DeviceEvent>, StatusCode> {
    let integration = {
        let home = s.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == id)
            .and_then(|device| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.id == cap && capability.writable)
                    .map(|capability| {
                        (
                            device.metadata.protocol.clone(),
                            device.metadata.address.clone(),
                            capability.clone(),
                        )
                    })
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
    if !integration.2.accepts(&value) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if integration.0.as_deref() == Some("zigbee") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.zigbee
            .command(address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "native Zigbee command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("matter") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.matter
            .command(&address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "native Matter command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("homekit") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.homekit
            .command(&address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "native HomeKit command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("zwave") {
        let address = integration
            .1
            .clone()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        s.zwave
            .command(&address, integration.2.kind, value.clone())
            .await
            .map_err(|error| {
                tracing::warn!(%error, "Z-Wave command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("bluetooth_gatt") {
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let key = bluetooth_gatt_command_key(address, &integration.2.kind);
        let target = s
            .bluetooth_gatt_commands
            .read()
            .await
            .get(&key)
            .cloned()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let bytes = encode_bluetooth_gatt_value(&value, &target.codec)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let write_type = if target
            .characteristic
            .properties
            .contains(CharPropFlags::WRITE)
        {
            WriteType::WithResponse
        } else {
            WriteType::WithoutResponse
        };
        target
            .peripheral
            .write(&target.characteristic, &bytes, write_type)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "Bluetooth GATT command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("wake_on_lan") && integration.2.kind == CapabilityKind::Wake
    {
        if value != CapabilityValue::Text("press".into()) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let config = s.config.load().wake_on_lan.clone();
        let target = config
            .targets
            .iter()
            .find(|target| integrations::wake_on_lan::device_address(&target.mac) == address)
            .ok_or(StatusCode::NOT_FOUND)?;
        integrations::wake_on_lan::wake(target)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "Wake-on-LAN command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("rest") {
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let rest = s.config.load().rest.clone();
        let resource = rest
            .resources
            .iter()
            .find(|resource| integrations::rest::address(&resource.id) == address)
            .ok_or(StatusCode::NOT_FOUND)?;
        integrations::rest::command(resource, &integration.2.kind, &value, rest.timeout_seconds)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "REST capability command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if let Some(protocol) = integration.0.as_deref()
        && let Some(recipe) = crate::integration_recipes::find(protocol)
        && recipe
            .commands
            .iter()
            .any(|command| command.capability == integration.2.kind)
    {
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let target = s
            .config
            .load()
            .services
            .recipe_targets
            .iter()
            .find(|target| {
                target.domain.trim() == protocol
                    && format!("service:{protocol}:{}", target.id) == address
            })
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)?;
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .cookie_store(true)
            .build()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        integrations::recipe_monitor::command(&client, &target, &integration.2.kind, &value)
            .await
            .map_err(|error| {
                tracing::warn!(%error, protocol, "integration recipe command failed");
                StatusCode::BAD_GATEWAY
            })?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("zigbee2mqtt") {
        let publisher = s
            .mqtt_client
            .read()
            .await
            .clone()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let name = integration
            .1
            .as_deref()
            .and_then(|address| address.strip_prefix("zigbee2mqtt:"))
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let (property, payload_value) = zigbee2mqtt_command(&integration.2.kind, &value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        publisher
            .client
            .publish(
                format!("{}/{name}/set", publisher.topic_prefix),
                QoS::AtLeastOnce,
                false,
                serde_json::to_vec(&serde_json::Value::Object(
                    [(property.to_owned(), payload_value)].into_iter().collect(),
                ))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
            )
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if integration.0.as_deref() == Some("mqtt") {
        let publisher = s
            .mqtt_client
            .read()
            .await
            .clone()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let address = integration
            .1
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let registry = s.mqtt_discovery.read().await;
        let entity = registry
            .values()
            .find(|entity| entity.address == address && entity.kind == integration.2.kind)
            .ok_or(StatusCode::NOT_FOUND)?;
        let topic = entity
            .command_topic_for(&value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let payload = entity
            .command_payload(&value)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        publisher
            .client
            .publish(topic, QoS::AtLeastOnce, false, payload)
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    if let Some(address) = integration.1.as_deref()
        && let Some((adapter, adapter_address)) = address.split_once(':')
    {
        let command = integrations::AdapterCommand {
            command_id: Uuid::new_v4(),
            adapter: adapter.into(),
            address: adapter_address.into(),
            capability: integration.2.kind,
            value: value.clone(),
            timestamp: Utc::now(),
        };
        s.adapter_tx
            .send(command)
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        record_device_command(s, id, cap, value, source).await;
        return Ok(None);
    }
    apply_local_capability_command(s, id, cap, &integration.2.kind, value, source)
        .await
        .map(Some)
}

async fn record_device_command(
    state: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    value: CapabilityValue,
    source: &str,
) {
    persist_device_timeline(
        state,
        DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id,
            event_type: "device_command_sent".into(),
            capability_id: Some(capability_id),
            capability_name: None,
            value: Some(value),
            source: source.into(),
            timestamp: Utc::now(),
        },
    )
    .await;
}

async fn apply_local_capability_command(
    s: &AppState,
    device_id: Uuid,
    capability_id: Uuid,
    kind: &CapabilityKind,
    value: CapabilityValue,
    source: &str,
) -> Result<DeviceEvent, StatusCode> {
    let state_update = cleaner_state_for_command(kind, &value);
    let event = apply_event(s, device_id, capability_id, value, source).await?;
    let Some((state_kind, state_value)) = state_update else {
        return Ok(event);
    };
    let state_capability_id = {
        let home = s.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == device_id)
            .and_then(|device| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.kind == state_kind)
                    .map(|capability| capability.id)
            })
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?
    };
    apply_event(
        s,
        device_id,
        state_capability_id,
        CapabilityValue::Text(state_value.into()),
        source,
    )
    .await?;
    if state_value == "returning" {
        let state = s.clone();
        let completion_source = source.to_string();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let still_returning = {
                let home = state.home.read().await;
                home.rooms
                    .iter()
                    .flat_map(|room| &room.devices)
                    .find(|device| device.id == device_id)
                    .and_then(|device| {
                        device
                            .capabilities
                            .iter()
                            .find(|capability| capability.id == state_capability_id)
                    })
                    .is_some_and(|capability| {
                        capability.value == CapabilityValue::Text("returning".into())
                    })
            };
            if still_returning {
                let _ = apply_event(
                    &state,
                    device_id,
                    state_capability_id,
                    CapabilityValue::Text("docked".into()),
                    &completion_source,
                )
                .await;
            }
        });
    }
    Ok(event)
}

fn cleaner_state_for_command(
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<(CapabilityKind, &'static str)> {
    match (kind, value) {
        (CapabilityKind::VacuumCommand, CapabilityValue::Text(command)) => match command.as_str() {
            "start" | "clean_spot" => Some((CapabilityKind::VacuumState, "cleaning")),
            "pause" => Some((CapabilityKind::VacuumState, "paused")),
            "stop" => Some((CapabilityKind::VacuumState, "idle")),
            "return_home" => Some((CapabilityKind::VacuumState, "returning")),
            "locate" => None,
            _ => None,
        },
        (CapabilityKind::VacuumAreas, CapabilityValue::TextList(_)) => {
            Some((CapabilityKind::VacuumState, "cleaning"))
        }
        (CapabilityKind::LawnMowerCommand, CapabilityValue::Text(command)) => {
            match command.as_str() {
                "start_mowing" => Some((CapabilityKind::LawnMowerState, "mowing")),
                "pause" => Some((CapabilityKind::LawnMowerState, "paused")),
                "dock" => Some((CapabilityKind::LawnMowerState, "returning")),
                _ => None,
            }
        }
        _ => None,
    }
}
fn zigbee2mqtt_command(
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Option<(&'static str, serde_json::Value)> {
    match kind {
        CapabilityKind::Switch => Some((
            "state",
            serde_json::Value::String(if *value == CapabilityValue::Boolean(true) {
                "ON".into()
            } else {
                "OFF".into()
            }),
        )),
        CapabilityKind::Brightness => {
            let brightness = value.number()?.clamp(0.0, 100.0);
            Some(("brightness", serde_json::json!((brightness * 2.54).round())))
        }
        CapabilityKind::CoverPosition => Some((
            "position",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::CoverTilt => {
            Some(("tilt", serde_json::json!(value.number()?.clamp(0.0, 100.0))))
        }
        CapabilityKind::Lock => Some((
            "state",
            serde_json::json!(if value.boolean()? { "LOCK" } else { "UNLOCK" }),
        )),
        CapabilityKind::TargetTemperature => Some((
            "occupied_heating_setpoint",
            serde_json::json!(value.number()?),
        )),
        CapabilityKind::ColorTemperature => {
            Some(("color_temp", serde_json::json!(value.number()?)))
        }
        CapabilityKind::ColorHue => Some(("color_hue", serde_json::json!(value.number()?))),
        CapabilityKind::ColorSaturation => {
            Some(("color_saturation", serde_json::json!(value.number()?)))
        }
        CapabilityKind::HvacMode => Some(("system_mode", serde_json::json!(value))),
        CapabilityKind::FanPresetMode => Some(("fan_mode", serde_json::json!(value))),
        CapabilityKind::FanPercentage => Some((
            "percentage",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::FanOscillating => Some((
            "oscillation",
            serde_json::json!(if value.boolean()? { "ON" } else { "OFF" }),
        )),
        CapabilityKind::FanDirection => Some(("direction", serde_json::json!(value))),
        CapabilityKind::TargetHumidity => Some((
            "target_humidity",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::ValvePosition => Some((
            "valve_position",
            serde_json::json!(value.number()?.clamp(0.0, 100.0)),
        )),
        CapabilityKind::Effect => Some(("effect", serde_json::json!(value))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_haven_commands_to_zigbee2mqtt_payload_values() {
        assert_eq!(
            zigbee2mqtt_command(&CapabilityKind::Switch, &CapabilityValue::Boolean(true)),
            Some(("state", serde_json::json!("ON")))
        );
        assert_eq!(
            zigbee2mqtt_command(&CapabilityKind::Brightness, &CapabilityValue::Number(50.0)),
            Some(("brightness", serde_json::json!(127.0)))
        );
        assert!(
            zigbee2mqtt_command(&CapabilityKind::Temperature, &CapabilityValue::Number(20.0))
                .is_none()
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::CoverPosition,
                &CapabilityValue::Number(75.0)
            ),
            Some(("position", serde_json::json!(75.0)))
        );
        assert_eq!(
            zigbee2mqtt_command(&CapabilityKind::Lock, &CapabilityValue::Boolean(true)),
            Some(("state", serde_json::json!("LOCK")))
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::FanOscillating,
                &CapabilityValue::Boolean(true)
            ),
            Some(("oscillation", serde_json::json!("ON")))
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::FanPercentage,
                &CapabilityValue::Number(65.0)
            ),
            Some(("percentage", serde_json::json!(65.0)))
        );
        assert_eq!(
            zigbee2mqtt_command(
                &CapabilityKind::TargetHumidity,
                &CapabilityValue::Number(55.0)
            ),
            Some(("target_humidity", serde_json::json!(55.0)))
        );
    }

    #[test]
    fn cleaner_commands_translate_to_domain_state_transitions() {
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::VacuumCommand,
                &CapabilityValue::Text("start".into()),
            ),
            Some((CapabilityKind::VacuumState, "cleaning"))
        );
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::VacuumAreas,
                &CapabilityValue::TextList(vec!["Lounge".into(), "Kitchen".into()]),
            ),
            Some((CapabilityKind::VacuumState, "cleaning"))
        );
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::LawnMowerCommand,
                &CapabilityValue::Text("dock".into()),
            ),
            Some((CapabilityKind::LawnMowerState, "returning"))
        );
        assert_eq!(
            cleaner_state_for_command(
                &CapabilityKind::VacuumCommand,
                &CapabilityValue::Text("locate".into()),
            ),
            None
        );
    }
}

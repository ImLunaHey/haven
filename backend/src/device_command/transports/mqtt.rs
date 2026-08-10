use crate::*;

use super::CapabilityCommandTarget;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    match target.protocol.as_deref() {
        Some("zigbee2mqtt") => publish_zigbee2mqtt(state, target, value).await?,
        Some("mqtt") => publish_discovered(state, target, value).await?,
        _ => return Ok(false),
    }
    Ok(true)
}

async fn publish_zigbee2mqtt(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let publisher = publisher(state).await?;
    let name = target
        .address
        .as_deref()
        .and_then(|address| address.strip_prefix("zigbee2mqtt:"))
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let (property, payload_value) = zigbee2mqtt_command(&target.capability.kind, value)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let payload = serde_json::to_vec(&serde_json::Value::Object(
        [(property.to_owned(), payload_value)].into_iter().collect(),
    ))
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    publisher
        .client
        .publish(
            format!("{}/{name}/set", publisher.topic_prefix),
            QoS::AtLeastOnce,
            false,
            payload,
        )
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)
}

async fn publish_discovered(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<(), StatusCode> {
    let publisher = publisher(state).await?;
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let registry = state.mqtt_discovery.read().await;
    let entity = registry
        .values()
        .find(|entity| entity.address == address && entity.kind == target.capability.kind)
        .ok_or(StatusCode::NOT_FOUND)?;
    let topic = entity
        .command_topic_for(value)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let payload = entity
        .command_payload(value)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    publisher
        .client
        .publish(topic, QoS::AtLeastOnce, false, payload)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)
}

async fn publisher(state: &AppState) -> Result<MqttPublisher, StatusCode> {
    state
        .mqtt_client
        .read()
        .await
        .clone()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)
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
        CapabilityKind::Brightness => Some((
            "brightness",
            serde_json::json!((value.number()?.clamp(0.0, 100.0) * 2.54).round()),
        )),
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
}

use crate::availability_runtime::record_availability_event;
use crate::{activity_runtime::record_activity, *};

pub(crate) async fn mqtt_adapter(s: AppState) {
    loop {
        let config = s.config.load().mqtt.clone();
        if !config.enabled {
            *s.mqtt_status.write().await = "disabled".into();
            *s.mqtt_client.write().await = None;
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        *s.mqtt_status.write().await = "connecting".into();
        if let Err(error) = run_mqtt_adapter(&s, &config).await {
            tracing::warn!(%error, "MQTT adapter stopped");
            *s.mqtt_status.write().await = "unavailable".into();
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
        *s.mqtt_client.write().await = None;
    }
}

async fn run_mqtt_adapter(s: &AppState, config: &config::MqttConfig) -> anyhow::Result<()> {
    let authority = config
        .broker
        .strip_prefix("mqtt://")
        .unwrap_or(&config.broker);
    let (host, port) = authority
        .rsplit_once(':')
        .map(|(host, port)| (host, port.parse::<u16>().unwrap_or(1883)))
        .unwrap_or((authority, 1883));
    let mut options = MqttOptions::new(format!("haven-{}", Uuid::new_v4()), host, port);
    options.set_keep_alive(std::time::Duration::from_secs(20));
    if !config.username.is_empty() {
        options.set_credentials(&config.username, &config.password);
    }
    let (client, mut eventloop) = AsyncClient::new(options, 64);
    client
        .subscribe(format!("{}/#", config.zigbee2mqtt_topic), QoS::AtLeastOnce)
        .await?;
    client
        .subscribe(format!("{}/#", config.discovery_topic), QoS::AtLeastOnce)
        .await?;
    *s.mqtt_client.write().await = Some(MqttPublisher {
        client: client.clone(),
        topic_prefix: config.zigbee2mqtt_topic.clone(),
    });
    *s.mqtt_status.write().await = "connected".into();
    loop {
        if s.config.load().mqtt != *config {
            return Ok(());
        }
        let event = tokio::time::timeout(std::time::Duration::from_secs(2), eventloop.poll()).await;
        let Ok(event) = event else {
            continue;
        };
        if let Event::Incoming(Incoming::Publish(message)) = event? {
            if message
                .topic
                .starts_with(&format!("{}/", config.discovery_topic))
            {
                let entities = integrations::mqtt_discovery_entities(
                    &config.discovery_topic,
                    &message.topic,
                    &message.payload,
                );
                for entity in entities {
                    if let Some(state_topic) = &entity.state_topic {
                        client.subscribe(state_topic, QoS::AtLeastOnce).await?;
                    }
                    if let Some(metadata_topic) = &entity.metadata_topic {
                        client.subscribe(metadata_topic, QoS::AtLeastOnce).await?;
                    }
                    if let Some(availability_topic) = &entity.availability_topic {
                        client
                            .subscribe(availability_topic, QoS::AtLeastOnce)
                            .await?;
                    }
                    let default_value = mqtt_default_observation(&entity);
                    record_discovery(
                        s,
                        integrations::DiscoveredDevice {
                            address: entity.address.clone(),
                            name: entity.name.clone(),
                            protocol: "mqtt".into(),
                            manufacturer: None,
                            model: None,
                            last_seen: Utc::now(),
                            rssi: None,
                            observations: vec![default_value],
                            scope: integrations::DiscoveryScope::Room,
                            provider: None,
                        },
                    )
                    .await;
                    s.mqtt_discovery
                        .write()
                        .await
                        .insert(format!("{}:{:?}", entity.address, entity.kind), entity);
                }
                continue;
            }
            let availability_entities = s
                .mqtt_discovery
                .read()
                .await
                .values()
                .filter(|entity| {
                    entity.availability_topic.as_deref() == Some(message.topic.as_str())
                })
                .cloned()
                .collect::<Vec<_>>();
            if !availability_entities.is_empty() {
                let mut addresses = std::collections::HashSet::new();
                for entity in availability_entities {
                    if addresses.insert(entity.address.clone())
                        && let Some(available) = entity.availability(&message.payload)
                    {
                        set_external_availability(s, &entity.address, available).await;
                    }
                }
                continue;
            }
            let segment_observations = {
                let mut registry = s.mqtt_discovery.write().await;
                registry
                    .values_mut()
                    .filter(|entity| {
                        entity.metadata_topic.as_deref() == Some(message.topic.as_str())
                    })
                    .filter_map(|entity| {
                        entity
                            .segment_observation(&message.payload)
                            .map(|observation| {
                                (entity.address.clone(), entity.name.clone(), observation)
                            })
                    })
                    .collect::<Vec<_>>()
            };
            for (address, name, observation) in segment_observations {
                ingest_observations(s, &address, &name, "mqtt", None, vec![observation]).await;
            }
            let prefix = format!("{}/", config.zigbee2mqtt_topic);
            if let Some(device_name) = message.topic.strip_prefix(&prefix)
                && !device_name.is_empty()
                && !device_name.contains('/')
                && device_name != "bridge"
                && let Ok(payload) = serde_json::from_slice::<serde_json::Value>(&message.payload)
            {
                let observations = integrations::zigbee2mqtt_observations(&payload);
                if !observations.is_empty() {
                    ingest_observations(
                        s,
                        &format!("zigbee2mqtt:{device_name}"),
                        device_name,
                        "zigbee2mqtt",
                        None,
                        observations,
                    )
                    .await;
                }
                continue;
            }
            let entities = s
                .mqtt_discovery
                .read()
                .await
                .values()
                .filter(|entity| entity.state_topic.as_deref() == Some(message.topic.as_str()))
                .cloned()
                .collect::<Vec<_>>();
            for entity in entities {
                if let Some(observation) = entity.observation(&message.payload) {
                    ingest_observations(
                        s,
                        &entity.address,
                        &entity.name,
                        "mqtt",
                        None,
                        vec![observation],
                    )
                    .await;
                }
            }
        }
    }
}

async fn set_external_availability(s: &AppState, address: &str, available: bool) {
    let changed = {
        let mut home = s.home.write().await;
        home.rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .and_then(|device| {
                if device.available == available {
                    return None;
                }
                device.available = available;
                if available {
                    device.metadata.last_seen = Some(Utc::now());
                }
                Some((device.id, device.name.clone()))
            })
    };
    let Some((device_id, name)) = changed else {
        return;
    };
    let timestamp = Utc::now();
    let _ = s.tx.send(RealtimeEvent::DeviceAvailabilityChanged {
        device_id,
        available,
        timestamp,
    });
    record_availability_event(s, device_id, available, "integration", timestamp).await;
    record_activity(
        s,
        "system",
        format!(
            "{name} is {}",
            if available { "online" } else { "unavailable" }
        ),
        if available {
            "Its integration reported that it is online."
        } else {
            "Its integration reported that it is offline."
        }
        .into(),
        if available {
            "Automations and controls can use it again."
        } else {
            "Haven will wait for the device to report online before sending controls."
        }
        .into(),
    )
    .await;
}

fn mqtt_default_observation(
    entity: &integrations::MqttDiscoveryEntity,
) -> integrations::ObservedCapability {
    if entity.kind == CapabilityKind::VacuumAreas {
        return integrations::ObservedCapability {
            name: None,
            kind: CapabilityKind::VacuumAreas,
            value: CapabilityValue::TextList(vec!["whole_home".into()]),
            unit: None,
            writable: entity.writable(),
            options: entity.options.clone(),
        };
    }
    entity
        .observation(b"0")
        .or_else(|| entity.observation(b"OFF"))
        .or_else(|| entity.observation(b"unknown"))
        .unwrap_or(integrations::ObservedCapability {
            name: None,
            kind: entity.kind.clone(),
            value: entity
                .options
                .first()
                .cloned()
                .map(CapabilityValue::Text)
                .unwrap_or_else(|| CapabilityValue::Text("unknown".into())),
            unit: entity.unit.clone(),
            writable: entity.writable(),
            options: entity.options.clone(),
        })
}

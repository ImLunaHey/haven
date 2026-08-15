use std::time::{Duration, Instant};

use crate::{
    AppState, integration_ingest::ingest_observations_with_metadata, integrations::roborock,
};

pub(crate) async fn roborock_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().roborock.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            *state.roborock_status.write().await = "disabled".into();
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            match roborock::Client::new(config.timeout_seconds) {
                Ok(client) => match client.devices(&config).await {
                    Ok(devices) => {
                        let mqtt = roborock::MqttClient::new(&config);
                        let mut devices = devices;
                        for device in &mut devices {
                            if device.online
                                && device.protocol.as_deref() == Some("1.0")
                                && let Ok(client) = &mqtt
                            {
                                match client.request(device, "get_status").await {
                                    Ok(result) => {
                                        let status = result
                                            .as_array()
                                            .and_then(|items| items.first())
                                            .unwrap_or(&result);
                                        if status.is_object() {
                                            roborock::apply_status(device, status);
                                        }
                                    }
                                    Err(error) => tracing::debug!(
                                        %error,
                                        device_id = device.id,
                                        "Roborock live status request failed"
                                    ),
                                }
                            }
                        }
                        let online = devices.iter().filter(|device| device.online).count();
                        for device in &devices {
                            ingest_observations_with_metadata(
                                &state,
                                &roborock::device_address(&device.id),
                                &device.name,
                                "roborock",
                                None,
                                Some("Roborock".into()),
                                Some(device.model.clone()),
                                roborock::observations(device),
                            )
                            .await;
                        }
                        *state.roborock_devices.write().await = devices
                            .iter()
                            .cloned()
                            .map(|device| (device.id.clone(), device))
                            .collect();
                        *state.roborock_status.write().await = if devices.is_empty() {
                            "unconfigured"
                        } else if online == devices.len() {
                            "connected"
                        } else if online > 0 {
                            "degraded"
                        } else {
                            "error"
                        }
                        .into();
                    }
                    Err(error) => {
                        tracing::warn!(%error, "Roborock account update failed");
                        *state.roborock_status.write().await = "error".into();
                    }
                },
                Err(_) => *state.roborock_status.write().await = "error".into(),
            }
        }
        if !config.enabled && !state.roborock_devices.read().await.is_empty() {
            state.roborock_devices.write().await.clear();
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

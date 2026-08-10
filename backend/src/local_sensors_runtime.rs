use crate::{
    AppState, integration_ingest::ingest_observations_with_metadata, integrations::local_sensors,
};
use std::time::Instant;
use tokio::time::Duration;

const PROTOCOLS: [&str; 6] = [
    "uptime",
    "local_ip",
    "cpuspeed",
    "season",
    "version",
    "worldclock",
];

pub(crate) async fn local_sensors_adapter(state: AppState) {
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().local_sensors.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if changed || !config.enabled {
            clear_discoveries(&state).await;
        }
        if !config.enabled {
            *state.local_sensors_status.write().await = "disabled".into();
        } else if changed
            || last_poll.is_none_or(|last| {
                last.elapsed() >= local_sensors::polling_delay(config.poll_seconds)
            })
        {
            last_poll = Some(Instant::now());
            poll_sensors(&state, &config).await;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn clear_discoveries(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| !PROTOCOLS.contains(&device.protocol.as_str()));
}

async fn poll_sensors(state: &AppState, config: &crate::config::LocalSensorConfig) {
    let latitude = state.config.load().household.latitude;
    let (devices, failures) = local_sensors::sample(config, latitude, state.started_at).await;
    for device in devices {
        ingest_observations_with_metadata(
            state,
            &device.address,
            &device.name,
            &device.protocol,
            None,
            Some(device.manufacturer),
            Some(device.model),
            device.observations,
        )
        .await;
    }
    *state.local_sensors_status.write().await = if failures == 0 {
        "connected"
    } else {
        "degraded"
    }
    .into();
}

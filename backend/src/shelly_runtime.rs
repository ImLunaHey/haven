use crate::{
    AppState,
    config::{ShellyConfig, ShellyDeviceConfig},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::shelly::{self, CoIoTNotification, DeviceInfo, ShellyClient},
};
use reqwest::Url;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use tokio::time::Duration;
use tokio::{sync::mpsc, task::JoinHandle};

struct RuntimeDevice {
    config: ShellyDeviceConfig,
    client: ShellyClient,
    identity: Option<DeviceInfo>,
    addresses: HashSet<String>,
    rpc_socket: Option<JoinHandle<()>>,
}

pub(crate) async fn shelly_adapter(state: AppState) {
    let mut previous = None;
    let mut devices = HashMap::<String, RuntimeDevice>::new();
    let (notification_tx, mut notification_rx) = mpsc::unbounded_channel();
    let (coiot_tx, mut coiot_rx) = mpsc::unbounded_channel();
    let mut coiot_socket = None;
    let mut last_poll = None;
    let mut last_reconcile = None;
    loop {
        let config = state.config.load().shelly.clone();
        let changed = previous.as_ref() != Some(&config);
        let missing = config.enabled && devices.len() < config.devices.len();
        if should_reconcile(changed, missing, last_reconcile, config.poll_seconds) {
            reconcile(&state, &config, &mut devices, &notification_tx).await;
            previous = Some(config.clone());
            last_reconcile = Some(Instant::now());
            if changed {
                last_poll = None;
            }
        }
        if config.enabled && coiot_socket.is_none() {
            coiot_socket = Some(tokio::spawn(shelly::supervise_coiot(coiot_tx.clone())));
        } else if !config.enabled
            && let Some(socket) = coiot_socket.take()
        {
            socket.abort();
        }
        if !config.enabled {
            *state.shelly_status.write().await = "disabled".into();
        } else if config.devices.is_empty() {
            *state.shelly_status.write().await = "unconfigured".into();
        } else if last_poll
            .is_none_or(|last: Instant| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            last_poll = Some(Instant::now());
            let failures = poll_all(&state, &mut devices).await;
            *state.shelly_status.write().await = poll_status(failures, devices.len()).into();
        }
        while let Ok(notification) = notification_rx.try_recv() {
            ingest_notification(&state, &devices, notification).await;
        }
        while let Ok(notification) = coiot_rx.try_recv() {
            ingest_coiot(&state, &mut devices, notification).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

fn should_reconcile(
    changed: bool,
    missing: bool,
    last_reconcile: Option<Instant>,
    retry_seconds: u64,
) -> bool {
    changed
        || (missing
            && last_reconcile
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(retry_seconds)))
}

async fn reconcile(
    state: &AppState,
    config: &ShellyConfig,
    devices: &mut HashMap<String, RuntimeDevice>,
    notification_tx: &mpsc::UnboundedSender<shelly::Notification>,
) {
    let configured = config
        .devices
        .iter()
        .map(|device| device.id.clone())
        .collect::<HashSet<_>>();
    let removed = devices
        .keys()
        .filter(|id| !configured.contains(*id))
        .cloned()
        .collect::<Vec<_>>();
    for id in removed {
        if let Some(runtime) = devices.remove(&id)
            && let Some(socket) = runtime.rpc_socket
        {
            socket.abort();
        }
    }
    for device in &config.devices {
        let unchanged = devices
            .get(&device.id)
            .is_some_and(|runtime| runtime.config == *device);
        if unchanged {
            continue;
        }
        if let Some(previous) = devices.remove(&device.id)
            && let Some(socket) = previous.rpc_socket
        {
            socket.abort();
        }
        match ShellyClient::connect(device, config).await {
            Ok(client) => {
                let rpc_socket = client.supports_rpc_notifications().then(|| {
                    tokio::spawn(shelly::supervise_notifications(
                        device.clone(),
                        notification_tx.clone(),
                    ))
                });
                devices.insert(
                    device.id.clone(),
                    RuntimeDevice {
                        config: device.clone(),
                        client,
                        identity: None,
                        addresses: HashSet::new(),
                        rpc_socket,
                    },
                );
            }
            Err(error) => {
                tracing::warn!(device = %device.id, %error, "could not configure Shelly client")
            }
        }
    }
    state.discoveries.write().await.retain(|discovery| {
        if discovery.protocol != "shelly" {
            return true;
        }
        shelly::parse_address(&discovery.address).is_ok_and(|(id, _)| configured.contains(id))
    });
}

async fn ingest_coiot(
    state: &AppState,
    devices: &mut HashMap<String, RuntimeDevice>,
    notification: CoIoTNotification,
) {
    let matching = devices
        .iter()
        .find(|(_, device)| {
            device.client.is_gen1()
                && coiot_matches(&device.config, device.identity.as_ref(), &notification)
        })
        .map(|(id, _)| id.clone());
    let Some(id) = matching else {
        return;
    };
    if let Some(device) = devices.get_mut(&id) {
        let _ = poll_device(state, device).await;
    }
}

fn coiot_matches(
    config: &ShellyDeviceConfig,
    identity: Option<&DeviceInfo>,
    notification: &CoIoTNotification,
) -> bool {
    let host_matches = Url::parse(&config.base_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .is_some_and(|host| host == notification.sender.to_string());
    let identity_matches = notification
        .device_id
        .as_ref()
        .is_some_and(|notification_id| {
            identity
                .is_some_and(|identity| normalize_identity(&identity.id).ends_with(notification_id))
        });
    host_matches || identity_matches
}

fn normalize_identity(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase()
}

async fn ingest_notification(
    state: &AppState,
    devices: &HashMap<String, RuntimeDevice>,
    notification: shelly::Notification,
) {
    let Some(device) = devices.get(&notification.configured_id) else {
        return;
    };
    for batch in
        shelly::notification_batches(&device.config.id, &device.config.name, &notification.params)
    {
        ingest_observations_with_metadata(
            state,
            &batch.address,
            &batch.name,
            "shelly",
            None,
            Some("Shelly".into()),
            None,
            batch.observations,
        )
        .await;
    }
}

async fn poll_all(state: &AppState, devices: &mut HashMap<String, RuntimeDevice>) -> usize {
    let mut failures = 0;
    for device in devices.values_mut() {
        if !poll_device(state, device).await {
            failures += 1;
        }
    }
    failures
}

async fn poll_device(state: &AppState, device: &mut RuntimeDevice) -> bool {
    match shelly::observe(&device.client, &device.config).await {
        Ok((info, batches)) => {
            let current = batches
                .iter()
                .map(|batch| batch.address.clone())
                .collect::<HashSet<_>>();
            for removed in device.addresses.difference(&current) {
                ingest_availability(state, removed, false, "shelly").await;
            }
            for batch in batches {
                ingest_observations_with_metadata(
                    state,
                    &batch.address,
                    &batch.name,
                    "shelly",
                    None,
                    Some("Shelly".into()),
                    Some(info.model.clone()),
                    batch.observations,
                )
                .await;
            }
            device.identity = Some(info);
            device.addresses = current;
            true
        }
        Err(error) => {
            tracing::warn!(device = %device.config.id, %error, "Shelly poll failed");
            for address in &device.addresses {
                ingest_availability(state, address, false, "shelly").await;
            }
            false
        }
    }
}

fn poll_status(failures: usize, total: usize) -> &'static str {
    match failures {
        0 => "connected",
        count if count == total => "error",
        _ => "degraded",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_distinguishes_complete_and_partial_outages() {
        assert_eq!(poll_status(0, 3), "connected");
        assert_eq!(poll_status(1, 3), "degraded");
        assert_eq!(poll_status(3, 3), "error");
    }

    #[test]
    fn coiot_matches_gen1_by_host_or_device_identity() {
        let config = ShellyDeviceConfig {
            id: "relay".into(),
            name: "Relay".into(),
            base_url: "http://10.0.0.42".into(),
            verify_tls: true,
            ..ShellyDeviceConfig::default()
        };
        let identity = DeviceInfo {
            id: "AABBCCDDEEFF".into(),
            model: "SHSW-1".into(),
            r#gen: 1,
            app: String::new(),
            ver: String::new(),
            auth_en: false,
        };
        assert!(coiot_matches(
            &config,
            Some(&identity),
            &CoIoTNotification {
                sender: "10.0.0.42".parse().expect("sender"),
                device_id: None,
            }
        ));
        assert!(coiot_matches(
            &config,
            Some(&identity),
            &CoIoTNotification {
                sender: "10.0.0.99".parse().expect("sender"),
                device_id: Some("ddeeff".into()),
            }
        ));
    }

    #[test]
    fn missing_clients_retry_on_the_reconcile_interval() {
        let recent = Instant::now();
        assert!(should_reconcile(true, false, Some(recent), 30));
        assert!(should_reconcile(false, true, None, 30));
        assert!(!should_reconcile(false, true, Some(recent), 30));
        assert!(!should_reconcile(false, false, None, 30));
    }
}

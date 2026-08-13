use std::{
    collections::HashSet,
    sync::{Arc, atomic::Ordering},
};

use matter_controller::{
    AttributePath, EventPath, EventReport, MatterController, Node, NodeInfo, Value,
};
use tokio::sync::{RwLock, mpsc};
use tokio::time::{Duration, sleep, timeout};

use super::{MatterObservationBatch, MatterService, command_key, metadata::DeviceIdentity};
use crate::integrations;

#[derive(Debug, Clone)]
pub(crate) enum RuntimeEvent {
    Observations(MatterObservationBatch),
    Availability { address: String, available: bool },
}

impl MatterService {
    pub(super) fn start_monitor(
        &self,
        controller: MatterController,
        info: matter_controller::NodeInfo,
    ) {
        let sender = self.observations.clone();
        if let Some(batch) = profile_seed_batch(&info) {
            let _ = sender.send(RuntimeEvent::Observations(batch));
        }
        let paths = self.command_paths.clone();
        let live_subscriptions = self.live_subscriptions.clone();
        let generation = self.generation.clone();
        let expected_generation = generation.load(Ordering::SeqCst);
        tokio::spawn(async move {
            monitor_node(
                controller,
                info,
                sender,
                paths,
                live_subscriptions,
                generation,
                expected_generation,
            )
            .await;
        });
    }
}

fn profile_seed_batch(info: &NodeInfo) -> Option<MatterObservationBatch> {
    profile_seed_batch_for(
        info.node_id,
        info.label.as_deref(),
        info.vendor_id,
        info.product_id,
    )
}

fn profile_seed_batch_for(
    node_id: u64,
    label: Option<&str>,
    vendor_id: Option<u16>,
    product_id: Option<u16>,
) -> Option<MatterObservationBatch> {
    let (manufacturer, model, observations) =
        integrations::matter_profile_seed(vendor_id, product_id)?;
    Some(MatterObservationBatch {
        address: format!("matter:{node_id:016X}"),
        name: label
            .filter(|label| !label.trim().is_empty())
            .map_or_else(|| model.clone(), str::to_owned),
        manufacturer: Some(manufacturer),
        model: Some(model),
        observations,
    })
}

async fn monitor_node(
    controller: MatterController,
    info: matter_controller::NodeInfo,
    sender: mpsc::UnboundedSender<RuntimeEvent>,
    command_paths: Arc<RwLock<std::collections::HashMap<String, AttributePath>>>,
    live_subscriptions: Arc<RwLock<HashSet<String>>>,
    generation: Arc<std::sync::atomic::AtomicU64>,
    expected_generation: u64,
) {
    let address = format!("matter:{:016X}", info.node_id);
    tracing::info!(node = %address, "starting Matter attribute monitor");
    let mut attempt = 0;
    let mut identity = DeviceIdentity::default();
    while generation.load(Ordering::SeqCst) == expected_generation {
        let node = controller.node(info.node_id);
        let had_subscription = monitor_session(MonitorSession {
            node: &node,
            address: &address,
            info: &info,
            sender: &sender,
            command_paths: &command_paths,
            live_subscriptions: &live_subscriptions,
            generation: &generation,
            expected_generation,
            announce_failures: attempt == 0 || attempt % 12 == 0,
            identity: &mut identity,
        })
        .await;
        if generation.load(Ordering::SeqCst) != expected_generation {
            break;
        }
        set_subscription_live(&live_subscriptions, &address, false).await;
        send_availability(&sender, &address, false);
        let delay = reconnect_delay(attempt);
        if attempt == 0 || had_subscription {
            tracing::info!(node = %address, ?delay, "Matter monitor will retry after disconnect");
        } else {
            tracing::debug!(node = %address, ?delay, "Matter monitor will retry after disconnect");
        }
        sleep(delay).await;
        attempt = if had_subscription {
            0
        } else {
            attempt.saturating_add(1)
        };
    }
}

struct MonitorSession<'a> {
    node: &'a Node,
    address: &'a str,
    info: &'a NodeInfo,
    sender: &'a mpsc::UnboundedSender<RuntimeEvent>,
    command_paths: &'a RwLock<std::collections::HashMap<String, AttributePath>>,
    live_subscriptions: &'a RwLock<HashSet<String>>,
    generation: &'a std::sync::atomic::AtomicU64,
    expected_generation: u64,
    announce_failures: bool,
    identity: &'a mut DeviceIdentity,
}

async fn monitor_session(context: MonitorSession<'_>) -> bool {
    let MonitorSession {
        node,
        address,
        info,
        sender,
        command_paths,
        live_subscriptions,
        generation,
        expected_generation,
        announce_failures,
        identity,
    } = context;
    // A subscription includes priming attribute reports, so a separate read is
    // redundant. More importantly, sleepy battery devices only offer a short
    // interaction window after input. Subscribing first lets a dial turn or
    // button press establish the durable stream instead of spending that wake
    // window on a full wildcard read and missing the event subscription.
    let capability_paths = super::read_plan::capability_paths_for(info.vendor_id, info.product_id);
    let subscription = match timeout(
        Duration::from_secs(30),
        node.subscribe(&capability_paths, &[switch_event_path()], 1, 60),
    )
    .await
    {
        Ok(Ok(subscription)) => {
            tracing::info!(node = %address, "Matter attribute subscription opened");
            set_subscription_live(live_subscriptions, address, true).await;
            send_availability(sender, address, true);
            subscription
        }
        Ok(Err(error)) => {
            log_attempt_failure(address, "attribute subscription", &error, announce_failures);
            send_availability(sender, address, false);
            return false;
        }
        Err(_) => {
            log_attempt_timeout(address, "attribute subscription", announce_failures);
            send_availability(sender, address, false);
            return false;
        }
    };
    super::subscription::run(
        subscription,
        super::subscription::Context {
            node,
            sender,
            command_paths,
            live_subscriptions,
            address,
            info,
            identity,
            generation,
            expected_generation,
        },
    )
    .await;
    true
}

pub(super) async fn set_subscription_live(
    live_subscriptions: &RwLock<HashSet<String>>,
    address: &str,
    live: bool,
) {
    let mut subscriptions = live_subscriptions.write().await;
    if live {
        subscriptions.insert(address.to_owned());
    } else {
        subscriptions.remove(address);
    }
}

fn log_attempt_failure(
    address: &str,
    operation: &str,
    error: &matter_controller::Error,
    announce: bool,
) {
    if announce {
        tracing::warn!(node = %address, operation, %error, "Matter monitor attempt failed");
    } else {
        tracing::debug!(node = %address, operation, %error, "Matter monitor attempt failed");
    }
}

fn log_attempt_timeout(address: &str, operation: &str, announce: bool) {
    if announce {
        tracing::warn!(node = %address, operation, "Matter monitor attempt timed out");
    } else {
        tracing::debug!(node = %address, operation, "Matter monitor attempt timed out");
    }
}

fn reconnect_delay(attempt: u32) -> Duration {
    Duration::from_secs(2_u64.saturating_mul(1_u64 << attempt.min(2)).min(5))
}

pub(super) async fn publish_reports(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    command_paths: &RwLock<std::collections::HashMap<String, AttributePath>>,
    address: &str,
    info: &matter_controller::NodeInfo,
    identity: &mut DeviceIdentity,
    reports: Vec<(AttributePath, Value)>,
) {
    let report_count = reports.len();
    let mut observations = Vec::new();
    let mut seen = HashSet::new();
    let mut ignored_paths = HashSet::new();
    for (path, value) in reports {
        identity.observe(path.endpoint, path.cluster, path.attribute, &value);
        let Some(observation) = integrations::matter_attribute_observation(
            path.endpoint,
            path.cluster,
            path.attribute,
            &value,
        ) else {
            ignored_paths.insert(format!(
                "{}:{:#06X}:{:#06X}",
                path.endpoint, path.cluster, path.attribute
            ));
            continue;
        };
        let observation = integrations::matter_profile_observation(
            info.vendor_id,
            info.product_id,
            path.endpoint,
            observation,
        );
        let key = command_key(address, &observation.kind);
        if observation.writable {
            command_paths.write().await.insert(key.clone(), path);
        }
        let observation_key = format!(
            "{key}:{}:{}",
            path.endpoint,
            observation.name.as_deref().unwrap_or_default()
        );
        if seen.insert(observation_key) {
            observations.push(observation);
        }
    }
    if observations.is_empty() {
        let mut ignored_paths = ignored_paths.into_iter().collect::<Vec<_>>();
        ignored_paths.sort_unstable();
        ignored_paths.truncate(32);
        if report_count > 1 {
            tracing::info!(
                node = %address,
                report_count,
                ignored_paths = ?ignored_paths,
                "initial Matter report contained no usable capabilities"
            );
        } else {
            tracing::debug!(
                node = %address,
                ignored_paths = ?ignored_paths,
                "Matter report contained no usable capability"
            );
        }
        return;
    }
    if report_count > 1 {
        tracing::info!(
            node = %address,
            report_count,
            capability_count = observations.len(),
            "mapped initial Matter attributes"
        );
    } else {
        tracing::debug!(
            node = %address,
            capability_count = observations.len(),
            "mapped Matter attribute report"
        );
    }
    let _ = sender.send(RuntimeEvent::Observations(MatterObservationBatch {
        address: address.into(),
        name: identity.name(info.label.as_deref(), info.node_id),
        manufacturer: identity.manufacturer(info.vendor_id),
        model: identity.model(info.product_id),
        observations,
    }));
}

pub(super) async fn publish_event(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    address: &str,
    info: &matter_controller::NodeInfo,
    identity: &DeviceIdentity,
    report: EventReport,
) {
    let EventReport::Data(item) = report else {
        return;
    };
    let (Some(endpoint), Some(cluster), Some(event)) =
        (item.path.endpoint, item.path.cluster, item.path.event)
    else {
        return;
    };
    let Some(observation) =
        integrations::matter_event_observation(endpoint, cluster, event, &item.value)
    else {
        return;
    };
    tracing::info!(
        node = %address,
        endpoint,
        cluster = format_args!("{cluster:#06X}"),
        event = format_args!("{event:#06X}"),
        "received Matter device event"
    );
    let observation = integrations::matter_profile_observation(
        info.vendor_id,
        info.product_id,
        endpoint,
        observation,
    );
    let _ = sender.send(RuntimeEvent::Observations(MatterObservationBatch {
        address: address.into(),
        name: identity.name(info.label.as_deref(), info.node_id),
        manufacturer: identity.manufacturer(info.vendor_id),
        model: identity.model(info.product_id),
        observations: vec![observation],
    }));
}

fn switch_event_path() -> EventPath {
    let mut path = EventPath::default();
    path.cluster = Some(0x003B);
    path.is_urgent = Some(true);
    path
}

pub(super) fn send_availability(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    address: &str,
    available: bool,
) {
    let _ = sender.send(RuntimeEvent::Availability {
        address: address.into(),
        available,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_events_preserve_the_canonical_node_address() {
        let (sender, mut receiver) = mpsc::unbounded_channel();
        send_availability(&sender, "matter:00000000DEADBEEF", false);

        assert!(matches!(
            receiver.try_recv(),
            Ok(RuntimeEvent::Availability { address, available: false })
                if address == "matter:00000000DEADBEEF"
        ));
    }

    #[test]
    fn generic_switch_events_are_urgent_and_endpoint_wildcarded() {
        let path = switch_event_path();

        assert_eq!(path.cluster, Some(0x003B));
        assert!(path.endpoint.is_none());
        assert_eq!(path.is_urgent, Some(true));
    }

    #[test]
    fn monitor_keeps_retrying_inside_a_sleepy_devices_wake_window() {
        assert_eq!(reconnect_delay(0), Duration::from_secs(2));
        assert_eq!(reconnect_delay(1), Duration::from_secs(4));
        assert_eq!(reconnect_delay(10), Duration::from_secs(5));
    }

    #[test]
    fn known_sleepy_controller_seeds_a_claimable_device_before_it_wakes() {
        let batch =
            profile_seed_batch_for(4, Some("Office Dual Buttons"), Some(0x117C), Some(0x8001))
                .expect("known controller profile");

        assert_eq!(batch.address, "matter:0000000000000004");
        assert_eq!(batch.name, "Office Dual Buttons");
        assert_eq!(batch.manufacturer.as_deref(), Some("IKEA of Sweden"));
        assert_eq!(batch.model.as_deref(), Some("BILRESA dual button"));
        assert_eq!(batch.observations.len(), 2);
    }
}

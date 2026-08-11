use std::{collections::HashSet, sync::Arc, sync::atomic::Ordering};

use matter_controller::{AttributePath, MatterController, ReadPath, SubscriptionEvent, Value};
use tokio::sync::{RwLock, mpsc};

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
        let paths = self.command_paths.clone();
        let generation = self.generation.clone();
        let expected_generation = generation.load(Ordering::SeqCst);
        tokio::spawn(async move {
            monitor_node(
                controller,
                info,
                sender,
                paths,
                generation,
                expected_generation,
            )
            .await;
        });
    }
}

async fn monitor_node(
    controller: MatterController,
    info: matter_controller::NodeInfo,
    sender: mpsc::UnboundedSender<RuntimeEvent>,
    command_paths: Arc<RwLock<std::collections::HashMap<String, AttributePath>>>,
    generation: Arc<std::sync::atomic::AtomicU64>,
    expected_generation: u64,
) {
    let node = controller.node(info.node_id);
    let address = format!("matter:{:016X}", info.node_id);
    if let Ok(report) = node.read(&[ReadPath::all()]).await {
        publish_reports(&sender, &command_paths, &address, &info, report).await;
    }
    let mut subscription = match node.subscribe(&[ReadPath::all()], &[], 1, 60).await {
        Ok(subscription) => {
            send_availability(&sender, &address, true);
            subscription
        }
        Err(error) => {
            tracing::warn!(node = %address, %error, "could not subscribe to Matter attributes");
            send_availability(&sender, &address, false);
            return;
        }
    };
    while generation.load(Ordering::SeqCst) == expected_generation {
        match subscription.next().await {
            Some(SubscriptionEvent::Report(report)) => {
                publish_reports(
                    &sender,
                    &command_paths,
                    &address,
                    &info,
                    vec![(report.path, report.value)],
                )
                .await;
            }
            Some(SubscriptionEvent::Lagged { dropped }) => {
                tracing::warn!(node = %address, dropped, "Matter reports were dropped; refreshing state");
                if let Ok(report) = node.read(&[ReadPath::all()]).await {
                    publish_reports(&sender, &command_paths, &address, &info, report).await;
                }
            }
            Some(SubscriptionEvent::Resubscribing { cause }) => {
                tracing::info!(node = %address, %cause, "Matter subscription is reconnecting");
                send_availability(&sender, &address, false);
            }
            Some(_) => {}
            None => break,
        }
    }
    send_availability(&sender, &address, false);
    let _ = subscription.cancel().await;
}

async fn publish_reports(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    command_paths: &RwLock<std::collections::HashMap<String, AttributePath>>,
    address: &str,
    info: &matter_controller::NodeInfo,
    reports: Vec<(AttributePath, Value)>,
) {
    let mut observations = Vec::new();
    let mut seen = HashSet::new();
    let mut identity = DeviceIdentity::default();
    for (path, value) in reports {
        identity.observe(path.endpoint, path.cluster, path.attribute, &value);
        let Some(observation) =
            integrations::matter_attribute_observation(path.cluster, path.attribute, &value)
        else {
            continue;
        };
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
        return;
    }
    let _ = sender.send(RuntimeEvent::Observations(MatterObservationBatch {
        address: address.into(),
        name: identity.name(info.label.as_deref(), info.node_id),
        manufacturer: identity.manufacturer(info.vendor_id),
        model: identity.model(info.product_id),
        observations,
    }));
}

fn send_availability(sender: &mpsc::UnboundedSender<RuntimeEvent>, address: &str, available: bool) {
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
}

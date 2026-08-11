use std::{collections::HashSet, sync::Arc, sync::atomic::Ordering};

use matter_controller::{AttributePath, MatterController, ReadPath, Value};
use tokio::sync::{RwLock, mpsc};
use tokio::time::{Duration, timeout};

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
    let mut identity = DeviceIdentity::default();
    tracing::info!(node = %address, "starting Matter attribute monitor");
    let initial_read = async {
        let report = node.read(&[ReadPath::all()]).await?;
        if report.is_empty() {
            node.read(&super::read_plan::initial_paths()).await
        } else {
            Ok(report)
        }
    };
    match timeout(Duration::from_secs(30), initial_read).await {
        Ok(Ok(report)) => {
            publish_reports(
                &sender,
                &command_paths,
                &address,
                &info,
                &mut identity,
                report,
            )
            .await;
        }
        Ok(Err(error)) => {
            tracing::warn!(node = %address, %error, "could not read initial Matter attributes");
        }
        Err(_) => {
            tracing::warn!(node = %address, "timed out reading initial Matter attributes");
        }
    }
    let subscription = match timeout(
        Duration::from_secs(30),
        node.subscribe(&[ReadPath::all()], &[], 1, 60),
    )
    .await
    {
        Ok(Ok(subscription)) => {
            tracing::info!(node = %address, "Matter attribute subscription opened");
            send_availability(&sender, &address, true);
            subscription
        }
        Ok(Err(error)) => {
            tracing::warn!(node = %address, %error, "could not subscribe to Matter attributes");
            send_availability(&sender, &address, false);
            return;
        }
        Err(_) => {
            tracing::warn!(node = %address, "timed out subscribing to Matter attributes");
            send_availability(&sender, &address, false);
            return;
        }
    };
    super::subscription::run(
        subscription,
        super::subscription::Context {
            node: &node,
            sender: &sender,
            command_paths: &command_paths,
            address: &address,
            info: &info,
            identity: &mut identity,
            generation: &generation,
            expected_generation,
        },
    )
    .await;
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
        let Some(observation) =
            integrations::matter_attribute_observation(path.cluster, path.attribute, &value)
        else {
            ignored_paths.insert(format!(
                "{}:{:#06X}:{:#06X}",
                path.endpoint, path.cluster, path.attribute
            ));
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
}

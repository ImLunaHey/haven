use std::{collections::HashMap, sync::atomic::Ordering};

use matter_controller::{AttributePath, ReadPath, Subscription, SubscriptionEvent};
use tokio::sync::{RwLock, mpsc};
use tokio::time::{Duration, MissedTickBehavior, interval, timeout};

use super::{
    metadata::DeviceIdentity,
    monitor::{RuntimeEvent, publish_reports, send_availability},
};

const AVAILABILITY_HEARTBEAT: Duration = Duration::from_secs(30);
const REFRESH_TIMEOUT: Duration = Duration::from_secs(30);

pub(super) struct Context<'a> {
    pub(super) node: &'a matter_controller::Node,
    pub(super) sender: &'a mpsc::UnboundedSender<RuntimeEvent>,
    pub(super) command_paths: &'a RwLock<HashMap<String, AttributePath>>,
    pub(super) address: &'a str,
    pub(super) info: &'a matter_controller::NodeInfo,
    pub(super) identity: &'a mut DeviceIdentity,
    pub(super) generation: &'a std::sync::atomic::AtomicU64,
    pub(super) expected_generation: u64,
}

pub(super) async fn run(mut subscription: Subscription, context: Context<'_>) {
    let mut liveness = Liveness::connected();
    let mut heartbeat = interval(AVAILABILITY_HEARTBEAT);
    heartbeat.set_missed_tick_behavior(MissedTickBehavior::Skip);
    heartbeat.tick().await;

    while context.generation.load(Ordering::SeqCst) == context.expected_generation {
        tokio::select! {
            _ = heartbeat.tick(), if liveness.can_heartbeat() => {
                send_availability(context.sender, context.address, true);
            }
            event = subscription.next() => match event {
                Some(SubscriptionEvent::Report(report)) => {
                    send_availability(context.sender, context.address, true);
                    publish_reports(
                        context.sender,
                        context.command_paths,
                        context.address,
                        context.info,
                        context.identity,
                        vec![(report.path, report.value)],
                    ).await;
                }
                Some(SubscriptionEvent::Lagged { dropped }) => {
                    tracing::warn!(node = %context.address, dropped, "Matter reports were dropped; refreshing state");
                    if let Ok(Ok(report)) = timeout(
                        REFRESH_TIMEOUT,
                        context.node.read(&[ReadPath::all()]),
                    ).await {
                        publish_reports(
                            context.sender,
                            context.command_paths,
                            context.address,
                            context.info,
                            context.identity,
                            report,
                        ).await;
                    }
                }
                Some(SubscriptionEvent::Resubscribing { cause }) => {
                    liveness.reconnecting();
                    tracing::info!(node = %context.address, %cause, "Matter subscription is reconnecting");
                    send_availability(context.sender, context.address, false);
                }
                Some(SubscriptionEvent::Established { subscription_id }) => {
                    liveness.established();
                    tracing::info!(node = %context.address, subscription_id, "Matter attribute subscription established");
                    send_availability(context.sender, context.address, true);
                }
                Some(_) => {}
                None => break,
            },
        }
    }
    send_availability(context.sender, context.address, false);
    let _ = subscription.cancel().await;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Liveness {
    established: bool,
}

impl Liveness {
    fn connected() -> Self {
        Self { established: true }
    }

    fn reconnecting(&mut self) {
        self.established = false;
    }

    fn established(&mut self) {
        self.established = true;
    }

    fn can_heartbeat(self) -> bool {
        self.established
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_heartbeats_pause_during_reconnection() {
        let mut liveness = Liveness::connected();
        assert!(liveness.can_heartbeat());

        liveness.reconnecting();
        assert!(!liveness.can_heartbeat());

        liveness.established();
        assert!(liveness.can_heartbeat());
    }
}

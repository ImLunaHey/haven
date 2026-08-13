use std::{
    collections::{HashMap, HashSet},
    sync::atomic::Ordering,
};

use matter_controller::{AttributePath, Subscription, SubscriptionEvent};
use tokio::sync::{RwLock, mpsc};
use tokio::time::{Duration, Instant, MissedTickBehavior, interval, timeout};

use super::{
    metadata::DeviceIdentity,
    monitor::{
        RuntimeEvent, publish_event, publish_reports, send_availability, set_subscription_live,
    },
};

const AVAILABILITY_HEARTBEAT: Duration = Duration::from_secs(30);
const REFRESH_TIMEOUT: Duration = Duration::from_secs(30);
const RESUBSCRIBE_WATCHDOG: Duration = Duration::from_secs(90);
const WATCHDOG_POLL: Duration = Duration::from_secs(5);

pub(super) struct Context<'a> {
    pub(super) node: &'a matter_controller::Node,
    pub(super) sender: &'a mpsc::UnboundedSender<RuntimeEvent>,
    pub(super) command_paths: &'a RwLock<HashMap<String, AttributePath>>,
    pub(super) live_subscriptions: &'a RwLock<HashSet<String>>,
    pub(super) address: &'a str,
    pub(super) info: &'a matter_controller::NodeInfo,
    pub(super) identity: &'a mut DeviceIdentity,
    pub(super) generation: &'a std::sync::atomic::AtomicU64,
    pub(super) expected_generation: u64,
}

pub(super) async fn run(mut subscription: Subscription, mut context: Context<'_>) {
    let mut liveness = Liveness::connected();
    let mut heartbeat = interval(AVAILABILITY_HEARTBEAT);
    heartbeat.set_missed_tick_behavior(MissedTickBehavior::Skip);
    heartbeat.tick().await;
    let mut watchdog = interval(WATCHDOG_POLL);
    watchdog.set_missed_tick_behavior(MissedTickBehavior::Skip);
    watchdog.tick().await;

    while context.generation.load(Ordering::SeqCst) == context.expected_generation {
        tokio::select! {
            biased;
            event = subscription.next() => {
                let Some(event) = event else { break };
                handle_event(event, &mut context, &mut liveness).await;
            }
            _ = heartbeat.tick(), if liveness.can_heartbeat() => {
                send_availability(context.sender, context.address, true);
            }
            _ = watchdog.tick() => {
                if liveness.recovery_timed_out(Instant::now()) {
                    tracing::warn!(
                        node = %context.address,
                        timeout_seconds = RESUBSCRIBE_WATCHDOG.as_secs(),
                        "Matter resubscription stalled; recreating the subscription"
                    );
                    break;
                }
            }
        }
    }
    set_subscription_live(context.live_subscriptions, context.address, false).await;
    send_availability(context.sender, context.address, false);
    let _ = subscription.cancel().await;
}

async fn handle_event(
    event: SubscriptionEvent,
    context: &mut Context<'_>,
    liveness: &mut Liveness,
) {
    match event {
        SubscriptionEvent::Report(report) => {
            set_subscription_live(context.live_subscriptions, context.address, true).await;
            send_availability(context.sender, context.address, true);
            publish_reports(
                context.sender,
                context.command_paths,
                context.address,
                context.info,
                context.identity,
                vec![(report.path, report.value)],
            )
            .await;
        }
        SubscriptionEvent::Event(report) if liveness.can_publish_events() => {
            publish_event(
                context.sender,
                context.address,
                context.info,
                context.identity,
                report,
            )
            .await;
        }
        SubscriptionEvent::Event(_) => {
            tracing::debug!(node = %context.address, "ignored priming Matter event");
        }
        SubscriptionEvent::Lagged { dropped } => {
            tracing::warn!(node = %context.address, dropped, "Matter reports were dropped; refreshing state");
            let capability_paths = super::read_plan::capability_paths_for(
                context.info.vendor_id,
                context.info.product_id,
            );
            if let Ok(Ok(report)) =
                timeout(REFRESH_TIMEOUT, context.node.read(&capability_paths)).await
            {
                publish_reports(
                    context.sender,
                    context.command_paths,
                    context.address,
                    context.info,
                    context.identity,
                    report,
                )
                .await;
            }
        }
        SubscriptionEvent::Resubscribing { cause } => {
            liveness.reconnecting(Instant::now());
            tracing::info!(node = %context.address, %cause, "Matter subscription is reconnecting");
            set_subscription_live(context.live_subscriptions, context.address, false).await;
            send_availability(context.sender, context.address, false);
        }
        SubscriptionEvent::Established { subscription_id } => {
            liveness.established();
            tracing::info!(node = %context.address, subscription_id, "Matter attribute subscription established");
            set_subscription_live(context.live_subscriptions, context.address, true).await;
            send_availability(context.sender, context.address, true);
        }
        _ => {}
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Liveness {
    established: bool,
    events_live: bool,
    reconnecting_since: Option<Instant>,
}

impl Liveness {
    fn connected() -> Self {
        Self {
            established: true,
            events_live: false,
            reconnecting_since: None,
        }
    }

    fn reconnecting(&mut self, now: Instant) {
        self.established = false;
        self.events_live = false;
        self.reconnecting_since.get_or_insert(now);
    }

    fn established(&mut self) {
        self.established = true;
        self.events_live = true;
        self.reconnecting_since = None;
    }

    fn can_heartbeat(self) -> bool {
        self.established
    }

    fn can_publish_events(self) -> bool {
        self.events_live
    }

    fn recovery_timed_out(self, now: Instant) -> bool {
        self.reconnecting_since
            .is_some_and(|started| now.saturating_duration_since(started) >= RESUBSCRIBE_WATCHDOG)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_heartbeats_pause_during_reconnection() {
        let now = Instant::now();
        let mut liveness = Liveness::connected();
        assert!(liveness.can_heartbeat());
        assert!(!liveness.can_publish_events());

        liveness.reconnecting(now);
        assert!(!liveness.can_heartbeat());
        assert!(!liveness.can_publish_events());

        liveness.established();
        assert!(liveness.can_heartbeat());
        assert!(liveness.can_publish_events());
    }

    #[test]
    fn stalled_recovery_keeps_its_first_deadline_until_established() {
        let started = Instant::now();
        let mut liveness = Liveness::connected();
        liveness.reconnecting(started);
        liveness.reconnecting(started + Duration::from_secs(30));

        assert!(
            !liveness.recovery_timed_out(started + RESUBSCRIBE_WATCHDOG - Duration::from_millis(1))
        );
        assert!(liveness.recovery_timed_out(started + RESUBSCRIBE_WATCHDOG));

        liveness.established();
        assert!(!liveness.recovery_timed_out(started + RESUBSCRIBE_WATCHDOG));
    }
}

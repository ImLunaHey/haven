use tokio::sync::mpsc;

use super::HomeKitObservationBatch;

#[derive(Debug, Clone)]
pub(crate) enum RuntimeEvent {
    Observations(HomeKitObservationBatch),
    Availability { address: String, available: bool },
}

pub(super) fn send_observations(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    batch: HomeKitObservationBatch,
) {
    let _ = sender.send(RuntimeEvent::Observations(batch));
}

pub(super) fn send_availability(
    sender: &mpsc::UnboundedSender<RuntimeEvent>,
    address: impl Into<String>,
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
    fn availability_events_preserve_the_accessory_address() {
        let (sender, mut receiver) = mpsc::unbounded_channel();
        send_availability(&sender, "homekit:AA:BB:CC:1", false);

        assert!(matches!(
            receiver.try_recv(),
            Ok(RuntimeEvent::Availability { address, available: false })
                if address == "homekit:AA:BB:CC:1"
        ));
    }
}

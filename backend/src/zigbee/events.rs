use std::{collections::VecDeque, sync::Arc};

use apis_saltans_coordinator::{
    Coordinator, Device as CoordinatorDeviceEvent, Event as CoordinatorEvent,
};
use tokio::sync::{RwLock, mpsc};

use super::{RuntimeEvent, ZigbeeService, attributes, device_lifecycle};
use crate::integrations::DiscoveredDevice;

pub(super) async fn handle(
    event: CoordinatorEvent,
    coordinator: &Coordinator,
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    runtime: &mpsc::UnboundedSender<RuntimeEvent>,
) {
    match event {
        CoordinatorEvent::Network(event) => service.mark_network(event).await,
        CoordinatorEvent::Device(event) => {
            handle_device(event, coordinator, service, discoveries, runtime).await;
        }
        CoordinatorEvent::Zcl { indication } => {
            attributes::handle_report(indication, service, runtime).await;
        }
    }
}

async fn handle_device(
    event: CoordinatorDeviceEvent,
    coordinator: &Coordinator,
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    runtime: &mpsc::UnboundedSender<RuntimeEvent>,
) {
    match event {
        CoordinatorDeviceEvent::Joined(address)
        | CoordinatorDeviceEvent::Announced(address)
        | CoordinatorDeviceEvent::Rejoined { address, .. } => {
            send_availability(runtime, device_lifecycle::platform_address(address), true);
            device_lifecycle::interview(coordinator, address, service, discoveries).await;
        }
        CoordinatorDeviceEvent::Left(address) => {
            let address = device_lifecycle::forget(service, discoveries, address).await;
            send_availability(runtime, address, false);
        }
        CoordinatorDeviceEvent::KeepAlive(destination) => {
            if let Some(address) =
                device_lifecycle::platform_address_for_short(service, destination.device()).await
            {
                send_availability(runtime, address, true);
            }
        }
    }
}

fn send_availability(
    runtime: &mpsc::UnboundedSender<RuntimeEvent>,
    address: String,
    available: bool,
) {
    if runtime
        .send(RuntimeEvent::Availability { address, available })
        .is_err()
    {
        tracing::warn!("Zigbee runtime event pipeline stopped");
    }
}

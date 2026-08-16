use crate::*;

mod gatt;
mod gatt_codec;
mod scanner;
pub(crate) use gatt::supervisor as bluetooth_gatt_supervisor;
pub(crate) use gatt_codec::{
    command_key as bluetooth_gatt_command_key, encode as encode_bluetooth_gatt_value,
};
pub(crate) use scanner::run as bluetooth_scanner;

pub(crate) async fn record_discovery(s: &AppState, discovery: integrations::DiscoveredDevice) {
    if s.home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .any(|device| device.metadata.address.as_deref() == Some(&discovery.address))
    {
        return;
    }
    let mut items = s.discoveries.write().await;
    if let Some(existing) = items
        .iter_mut()
        .find(|item| item.address == discovery.address)
    {
        existing.name = discovery.name;
        existing.protocol = discovery.protocol;
        existing.manufacturer = discovery.manufacturer;
        existing.model = discovery.model;
        existing.last_seen = discovery.last_seen;
        existing.rssi = discovery.rssi;
        existing.provider = discovery.provider;
        for observation in discovery.observations {
            if let Some(current) = existing
                .observations
                .iter_mut()
                .find(|current| current.kind == observation.kind)
            {
                *current = observation;
            } else {
                existing.observations.push(observation);
            }
        }
        drop(items);
        send_discovery_changed(s);
        return;
    }
    if items.len() >= 200 {
        items.pop_back();
    }
    items.push_front(discovery);
    drop(items);
    send_discovery_changed(s);
}

fn send_discovery_changed(state: &AppState) {
    let _ = state.tx.send(RealtimeEvent::NativeDiscoveryChanged);
}

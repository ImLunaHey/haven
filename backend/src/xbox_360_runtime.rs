use crate::{
    AppState,
    domain::{CapabilityKind, CapabilityValue, RealtimeEvent},
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
    integrations::xbox_360::{self, Announcement, Presence, PresenceLeases},
    state_engine::apply_event,
};
use std::{collections::HashSet, time::Duration};

const RECEIVE_BUFFER_BYTES: usize = 4_096;
const RETRY_SECONDS: u64 = 5;

pub(crate) async fn xbox_360_adapter(state: AppState) {
    let mut previously_enabled = false;
    loop {
        if !state.config.load().upnp.enabled {
            if previously_enabled {
                clear_discoveries(&state).await;
                mark_claimed_unavailable(&state).await;
                state.upnp.set_xbox_presence_count(0);
            }
            previously_enabled = false;
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        }
        if !previously_enabled {
            mark_claimed_unavailable(&state).await;
        }
        previously_enabled = true;
        if let Err(error) = listen(&state).await {
            state.upnp.set_xbox_presence_count(0);
            tracing::warn!(%error, "Xbox 360 LAN presence listener stopped");
            tokio::time::sleep(Duration::from_secs(RETRY_SECONDS)).await;
        }
    }
}

async fn listen(state: &AppState) -> anyhow::Result<()> {
    let socket = xbox_360::bind_listener()?;
    let mut leases = PresenceLeases::new();
    let mut buffer = [0_u8; RECEIVE_BUFFER_BYTES];
    let mut expiry_tick = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            received = socket.recv_from(&mut buffer) => {
                let (length, source) = received?;
                if let Some(announcement) = xbox_360::parse_announcement(&buffer[..length], source) {
                    handle_announcement(state, &mut leases, announcement).await;
                }
            }
            _ = expiry_tick.tick() => {
                if !state.config.load().upnp.enabled {
                    for presence in leases.drain() {
                        mark_offline(state, &presence).await;
                    }
                    clear_discoveries(state).await;
                    state.upnp.set_xbox_presence_count(0);
                    return Ok(());
                }
                for presence in leases.expire(std::time::Instant::now()) {
                    mark_offline(state, &presence).await;
                }
                state.upnp.set_xbox_presence_count(leases.device_count());
            }
        }
    }
}

async fn handle_announcement(
    state: &AppState,
    leases: &mut PresenceLeases,
    announcement: Announcement,
) {
    match announcement {
        Announcement::Alive(presence) => {
            if let Some(replaced) = leases.upsert(presence.clone(), std::time::Instant::now()) {
                mark_offline(state, &replaced).await;
            }
            ingest_presence(state, &presence).await;
        }
        Announcement::Byebye { service_id } => {
            if let Some(presence) = leases.remove(&service_id) {
                mark_offline(state, &presence).await;
            }
        }
    }
    state.upnp.set_xbox_presence_count(leases.device_count());
}

async fn ingest_presence(state: &AppState, presence: &Presence) {
    let address = xbox_360::address(&presence.device_id);
    let network_client = {
        let network = state.network.read().await;
        xbox_360::matching_network_client(presence.source_ip, &network.clients).cloned()
    };
    ingest_observations_with_metadata(
        state,
        &address,
        "Xbox 360",
        "xbox_360",
        None,
        Some("Microsoft".into()),
        Some("Xbox 360".into()),
        xbox_360::observations(presence, network_client.as_ref()),
    )
    .await;
}

async fn mark_offline(state: &AppState, presence: &Presence) {
    let address = xbox_360::address(&presence.device_id);
    set_console_active(state, &address, false).await;
    ingest_availability(state, &address, false, "xbox_360").await;
    remove_discovery(state, &address).await;
}

async fn set_console_active(state: &AppState, address: &str, active: bool) {
    let target = {
        let home = state.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.metadata.address.as_deref() == Some(address))
            .and_then(|device| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| {
                        capability.kind == CapabilityKind::Running
                            && capability.name == "Console active"
                    })
                    .map(|capability| (device.id, capability.id))
            })
    };
    if let Some((device_id, capability_id)) = target {
        let _ = apply_event(
            state,
            device_id,
            capability_id,
            CapabilityValue::Boolean(active),
            "xbox_360",
        )
        .await;
    }
}

async fn mark_claimed_unavailable(state: &AppState) {
    let addresses = {
        let home = state.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .filter(|device| device.metadata.protocol.as_deref() == Some("xbox_360"))
            .filter_map(|device| device.metadata.address.clone())
            .collect::<HashSet<_>>()
    };
    for address in addresses {
        ingest_availability(state, &address, false, "xbox_360").await;
    }
}

async fn clear_discoveries(state: &AppState) {
    let changed = {
        let mut discoveries = state.discoveries.write().await;
        let previous = discoveries.len();
        discoveries.retain(|device| device.protocol != "xbox_360");
        discoveries.len() != previous
    };
    if changed {
        let _ = state.tx.send(RealtimeEvent::NativeDiscoveryChanged);
    }
}

async fn remove_discovery(state: &AppState, address: &str) {
    let changed = {
        let mut discoveries = state.discoveries.write().await;
        let previous = discoveries.len();
        discoveries.retain(|device| device.address != address);
        discoveries.len() != previous
    };
    if changed {
        let _ = state.tx.send(RealtimeEvent::NativeDiscoveryChanged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xbox_presence_uses_a_dedicated_protocol_identity() {
        assert_eq!(
            xbox_360::address("10000000-0000-0000-0200-00125A8A0960"),
            "xbox_360:10000000-0000-0000-0200-00125a8a0960"
        );
    }
}

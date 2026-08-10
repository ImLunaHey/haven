use btleplug::{
    api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter},
    platform::Manager,
};
use futures::StreamExt;
use uuid::Uuid;

use crate::{app_state::AppState, integration_ingest::ingest_observations, integrations};

pub(crate) async fn run(state: AppState) {
    loop {
        if !state.config.load().bluetooth.enabled {
            *state.bluetooth_status.write().await = "disabled".into();
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        *state.bluetooth_status.write().await = "starting".into();
        if let Err(error) = scan(&state).await {
            tracing::warn!(%error, "native Bluetooth scan stopped");
            *state.bluetooth_status.write().await = "unavailable".into();
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
    }
}

async fn scan(state: &AppState) -> anyhow::Result<()> {
    let initial_config = state.config.load().bluetooth.clone();
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let adapter = adapters
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("no Bluetooth adapter found"))?;
    let mut events = adapter.events().await?;
    adapter.start_scan(ScanFilter::default()).await?;
    *state.bluetooth_status.write().await = "scanning".into();
    let bthome_uuid = Uuid::from_u128(0x0000fcd2_0000_1000_8000_00805f9b34fb);
    let mut config_tick = tokio::time::interval(std::time::Duration::from_secs(2));
    loop {
        tokio::select! {
            _ = config_tick.tick() => {
                if state.config.load().bluetooth != initial_config {
                    adapter.stop_scan().await?;
                    return Ok(());
                }
            }
            Some(event) = events.next() => {
                if let CentralEvent::ServiceDataAdvertisement { id, service_data } = event
                    && let Some(data) = service_data.get(&bthome_uuid)
                {
                    ingest_advertisement(state, &adapter, id, data).await?;
                }
            }
            else => return Err(anyhow::anyhow!("Bluetooth event stream ended")),
        }
    }
}

async fn ingest_advertisement(
    state: &AppState,
    adapter: &btleplug::platform::Adapter,
    id: btleplug::platform::PeripheralId,
    data: &[u8],
) -> anyhow::Result<()> {
    let peripheral = adapter.peripheral(&id).await?;
    let properties = peripheral.properties().await?;
    let address = properties
        .as_ref()
        .map(|value| value.address.to_string())
        .unwrap_or_else(|| format!("{id:?}"));
    let configured_key = state
        .config
        .load()
        .bluetooth
        .keys
        .iter()
        .find(|(configured, _)| configured.eq_ignore_ascii_case(&address))
        .map(|(_, key)| key.clone());
    let observations = if data.first().is_some_and(|info| info & 1 == 1) {
        let Some(key) = configured_key.as_deref().and_then(parse_hex_array::<16>) else {
            return Ok(());
        };
        let Some(mac) = parse_bluetooth_mac(&address) else {
            return Ok(());
        };
        let Some((counter, observations)) =
            integrations::decode_bthome_v2_encrypted(data, &mac, &key)
        else {
            return Ok(());
        };
        let mut counters = state.bthome_counters.write().await;
        if counters
            .get(&address)
            .is_some_and(|previous| counter <= *previous)
        {
            return Ok(());
        }
        counters.insert(address.clone(), counter);
        observations
    } else {
        // Once a device has a key, reject plaintext packets from its address
        // instead of allowing an attacker to downgrade it to unencrypted data.
        if configured_key.is_some() {
            return Ok(());
        }
        integrations::decode_bthome_v2(data)
    };
    if observations.is_empty() {
        return Ok(());
    }
    let name = properties
        .as_ref()
        .and_then(|value| value.local_name.clone())
        .unwrap_or_else(|| "BTHome sensor".into());
    let rssi = properties.as_ref().and_then(|value| value.rssi);
    ingest_observations(state, &address, &name, "bthome_v2", rssi, observations).await;
    Ok(())
}

fn parse_hex_array<const N: usize>(value: &str) -> Option<[u8; N]> {
    hex::decode(value).ok()?.try_into().ok()
}

fn parse_bluetooth_mac(address: &str) -> Option<[u8; 6]> {
    let compact = address.replace([':', '-'], "");
    let mut mac = parse_hex_array::<6>(&compact)?;
    mac.reverse();
    Some(mac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bthome_addresses_are_converted_to_little_endian_mac_bytes() {
        assert_eq!(
            parse_bluetooth_mac("AA:BB:CC:DD:EE:FF"),
            Some([0xFF, 0xEE, 0xDD, 0xCC, 0xBB, 0xAA])
        );
        assert_eq!(parse_bluetooth_mac("invalid"), None);
    }
}

use crate::*;

pub(crate) async fn bluetooth_scanner(s: AppState) {
    loop {
        if !s.config.load().bluetooth.enabled {
            *s.bluetooth_status.write().await = "disabled".into();
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            continue;
        }
        *s.bluetooth_status.write().await = "starting".into();
        if let Err(error) = run_bluetooth_scan(&s).await {
            tracing::warn!(%error, "native Bluetooth scan stopped");
            *s.bluetooth_status.write().await = "unavailable".into();
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
    }
}

async fn run_bluetooth_scan(s: &AppState) -> anyhow::Result<()> {
    let initial_config = s.config.load().bluetooth.clone();
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let adapter = adapters
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("no Bluetooth adapter found"))?;
    let mut events = adapter.events().await?;
    adapter.start_scan(ScanFilter::default()).await?;
    *s.bluetooth_status.write().await = "scanning".into();
    let bthome_uuid = Uuid::from_u128(0x0000fcd2_0000_1000_8000_00805f9b34fb);
    let mut config_tick = tokio::time::interval(std::time::Duration::from_secs(2));
    loop {
        tokio::select! {
            _ = config_tick.tick() => {
                if s.config.load().bluetooth != initial_config {
                    adapter.stop_scan().await?;
                    return Ok(());
                }
            }
            Some(event) = events.next() => {
                if let CentralEvent::ServiceDataAdvertisement { id, service_data } = event
                    && let Some(data) = service_data.get(&bthome_uuid)
                {
                    let peripheral = adapter.peripheral(&id).await?;
                    let properties = peripheral.properties().await?;
                    let address = properties
                        .as_ref()
                        .map(|value| value.address.to_string())
                        .unwrap_or_else(|| format!("{id:?}"));
                    let configured_key = s
                        .config
                        .load()
                        .bluetooth
                        .keys
                        .iter()
                        .find(|(configured, _)| configured.eq_ignore_ascii_case(&address))
                        .map(|(_, key)| key.clone());
                    let observations = if data.first().is_some_and(|info| info & 1 == 1) {
                        let Some(key) = configured_key
                            .as_deref()
                            .and_then(parse_hex_array::<16>)
                        else {
                            continue;
                        };
                        let Some(mac) = parse_bluetooth_mac(&address) else {
                            continue;
                        };
                        let Some((counter, observations)) =
                            integrations::decode_bthome_v2_encrypted(data, &mac, &key)
                        else {
                            continue;
                        };
                        let mut counters = s.bthome_counters.write().await;
                        if counters
                            .get(&address)
                            .is_some_and(|previous| counter <= *previous)
                        {
                            continue;
                        }
                        counters.insert(address.clone(), counter);
                        observations
                    } else {
                        // Once a device has a key, reject plaintext packets from its address
                        // instead of allowing an attacker to downgrade it to unencrypted data.
                        if configured_key.is_some() {
                            continue;
                        }
                        integrations::decode_bthome_v2(data)
                    };
                    if observations.is_empty() {
                        continue;
                    }
                    let name = properties
                        .as_ref()
                        .and_then(|value| value.local_name.clone())
                        .unwrap_or_else(|| "BTHome sensor".into());
                    let rssi = properties.as_ref().and_then(|value| value.rssi);
                    ingest_observations(
                        s,
                        &address,
                        &name,
                        "bthome_v2",
                        rssi,
                        observations,
                    )
                    .await;
                }
            }
            else => return Err(anyhow::anyhow!("Bluetooth event stream ended")),
        }
    }
}

pub(crate) async fn bluetooth_gatt_supervisor(state: AppState) {
    let mut applied: Option<config::BluetoothConfig> = None;
    let mut tasks: Vec<tokio::task::JoinHandle<()>> = Vec::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(2));
    loop {
        tick.tick().await;
        let next = state.config.load().bluetooth.clone();
        if applied.as_ref() == Some(&next) {
            continue;
        }
        for task in tasks.drain(..) {
            task.abort();
        }
        state.bluetooth_gatt_commands.write().await.clear();
        applied = Some(next.clone());
        if !next.enabled || !next.active_scan || next.gatt_devices.is_empty() {
            continue;
        }
        let manager = match Manager::new().await {
            Ok(manager) => manager,
            Err(error) => {
                tracing::warn!(%error, "could not create Bluetooth GATT manager");
                applied = None;
                continue;
            }
        };
        let adapters = match manager.adapters().await {
            Ok(adapters) => adapters,
            Err(error) => {
                tracing::warn!(%error, "could not list Bluetooth adapters for GATT");
                applied = None;
                continue;
            }
        };
        let adapter = if next.adapter == "auto" {
            adapters.into_iter().next()
        } else {
            let mut selected = None;
            for adapter in adapters {
                if adapter
                    .adapter_info()
                    .await
                    .is_ok_and(|name| name.contains(&next.adapter))
                {
                    selected = Some(adapter);
                    break;
                }
            }
            selected
        };
        let Some(adapter) = adapter else {
            tracing::warn!(adapter = %next.adapter, "configured Bluetooth adapter was not found");
            applied = None;
            continue;
        };
        if let Err(error) = adapter.start_scan(ScanFilter::default()).await {
            tracing::warn!(%error, "could not start active Bluetooth GATT scan");
            applied = None;
            continue;
        }
        for device in next.gatt_devices {
            let task_state = state.clone();
            let task_adapter = adapter.clone();
            tasks.push(tokio::spawn(async move {
                bluetooth_gatt_device_loop(task_state, task_adapter, device).await;
            }));
        }
    }
}

async fn bluetooth_gatt_device_loop(
    state: AppState,
    adapter: btleplug::platform::Adapter,
    config: config::BluetoothGattDeviceConfig,
) {
    loop {
        if let Err(error) = bluetooth_gatt_session(&state, &adapter, &config).await {
            tracing::warn!(device = %config.name, %error, "Bluetooth GATT session disconnected");
        }
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}

async fn bluetooth_gatt_session(
    state: &AppState,
    adapter: &btleplug::platform::Adapter,
    device_config: &config::BluetoothGattDeviceConfig,
) -> anyhow::Result<()> {
    let peripheral = loop {
        let mut found = None;
        for candidate in adapter.peripherals().await? {
            if candidate.properties().await?.is_some_and(|properties| {
                properties
                    .address
                    .to_string()
                    .eq_ignore_ascii_case(&device_config.address)
            }) {
                found = Some(candidate);
                break;
            }
        }
        if let Some(peripheral) = found {
            break peripheral;
        }
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    };
    if !peripheral.is_connected().await? {
        tokio::time::timeout(std::time::Duration::from_secs(20), peripheral.connect())
            .await
            .map_err(|_| anyhow::anyhow!("connection timed out"))??;
    }
    peripheral.discover_services().await?;
    let characteristics = peripheral.characteristics();
    let address = format!(
        "bluetooth-gatt:{}",
        device_config.address.to_ascii_uppercase()
    );
    let mut codecs = HashMap::new();
    for characteristic in &characteristics {
        let Some(codec) = bluetooth_gatt_codec(characteristic.uuid, device_config) else {
            continue;
        };
        codecs.insert(characteristic.uuid, codec.clone());
        if codec.writable
            && characteristic
                .properties
                .intersects(CharPropFlags::WRITE | CharPropFlags::WRITE_WITHOUT_RESPONSE)
        {
            state.bluetooth_gatt_commands.write().await.insert(
                bluetooth_gatt_command_key(&address, &codec.kind),
                BluetoothGattCommandTarget {
                    peripheral: peripheral.clone(),
                    characteristic: characteristic.clone(),
                    codec: codec.clone(),
                },
            );
        }
    }
    read_bluetooth_gatt_characteristics(
        state,
        &peripheral,
        &characteristics,
        &codecs,
        &address,
        device_config,
    )
    .await;
    let mut notifications = peripheral.notifications().await?;
    for characteristic in &characteristics {
        if codecs.contains_key(&characteristic.uuid)
            && characteristic
                .properties
                .intersects(CharPropFlags::NOTIFY | CharPropFlags::INDICATE)
            && let Err(error) = peripheral.subscribe(characteristic).await
        {
            tracing::debug!(%error, uuid = %characteristic.uuid, "GATT notification is unavailable; polling remains active");
        }
    }
    let mut poll =
        tokio::time::interval(std::time::Duration::from_secs(device_config.poll_seconds));
    poll.tick().await;
    loop {
        tokio::select! {
            _ = poll.tick() => {
                if !peripheral.is_connected().await? {
                    anyhow::bail!("device disconnected");
                }
                read_bluetooth_gatt_characteristics(state, &peripheral, &characteristics, &codecs, &address, device_config).await;
            }
            Some(notification) = notifications.next() => {
                let Some(codec) = codecs.get(&notification.uuid) else { continue };
                if let Some(observation) = decode_bluetooth_gatt_value(&notification.value, codec) {
                    ingest_observations(state, &address, &device_config.name, "bluetooth_gatt", None, vec![observation]).await;
                }
            }
            else => anyhow::bail!("notification stream ended"),
        }
    }
}

async fn read_bluetooth_gatt_characteristics(
    state: &AppState,
    peripheral: &btleplug::platform::Peripheral,
    characteristics: &BTreeSet<Characteristic>,
    codecs: &HashMap<Uuid, config::BluetoothGattCharacteristicConfig>,
    address: &str,
    device_config: &config::BluetoothGattDeviceConfig,
) {
    let mut observations = Vec::new();
    for characteristic in characteristics {
        let Some(codec) = codecs.get(&characteristic.uuid) else {
            continue;
        };
        if !characteristic.properties.contains(CharPropFlags::READ) {
            continue;
        }
        match peripheral.read(characteristic).await {
            Ok(bytes) => {
                if let Some(observation) = decode_bluetooth_gatt_value(&bytes, codec) {
                    observations.push(observation);
                }
            }
            Err(error) => {
                tracing::debug!(%error, uuid = %characteristic.uuid, "GATT characteristic read failed")
            }
        }
    }
    if !observations.is_empty() {
        ingest_observations(
            state,
            address,
            &device_config.name,
            "bluetooth_gatt",
            None,
            observations,
        )
        .await;
    }
}

fn bluetooth_gatt_codec(
    uuid: Uuid,
    device: &config::BluetoothGattDeviceConfig,
) -> Option<config::BluetoothGattCharacteristicConfig> {
    if let Some(codec) = device
        .characteristics
        .iter()
        .find(|codec| Uuid::parse_str(&codec.uuid).ok() == Some(uuid))
    {
        return Some(codec.clone());
    }
    let short =
        |value: u16| Uuid::from_u128((u128::from(value) << 96) | 0x0000_1000_8000_0080_5f9b_34fb);
    let (kind, format, scale, unit) = if uuid == short(0x2A6E) {
        (
            CapabilityKind::Temperature,
            config::BluetoothGattValueFormat::Int16Le,
            0.01,
            "°C",
        )
    } else if uuid == short(0x2A6F) {
        (
            CapabilityKind::Humidity,
            config::BluetoothGattValueFormat::Uint16Le,
            0.01,
            "%",
        )
    } else if uuid == short(0x2A6D) {
        (
            CapabilityKind::Pressure,
            config::BluetoothGattValueFormat::Uint32Le,
            0.001,
            "hPa",
        )
    } else if uuid == short(0x2A19) {
        (
            CapabilityKind::Battery,
            config::BluetoothGattValueFormat::Uint8,
            1.0,
            "%",
        )
    } else {
        return None;
    };
    Some(config::BluetoothGattCharacteristicConfig {
        uuid: uuid.to_string(),
        kind,
        format,
        scale,
        offset: 0.0,
        unit: unit.into(),
        writable: false,
    })
}

fn decode_bluetooth_gatt_value(
    bytes: &[u8],
    codec: &config::BluetoothGattCharacteristicConfig,
) -> Option<integrations::ObservedCapability> {
    use config::BluetoothGattValueFormat as Format;
    let value = match codec.format {
        Format::Boolean => CapabilityValue::Boolean(*bytes.first()? != 0),
        Format::Utf8 => CapabilityValue::Text(String::from_utf8(bytes.to_vec()).ok()?),
        Format::Uint8 => {
            CapabilityValue::Number(f64::from(*bytes.first()?) * codec.scale + codec.offset)
        }
        Format::Uint16Le => CapabilityValue::Number(
            f64::from(u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
        Format::Int16Le => CapabilityValue::Number(
            f64::from(i16::from_le_bytes(bytes.get(..2)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
        Format::Uint32Le => CapabilityValue::Number(
            u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64 * codec.scale
                + codec.offset,
        ),
        Format::Int32Le => CapabilityValue::Number(
            i32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64 * codec.scale
                + codec.offset,
        ),
        Format::Float32Le => CapabilityValue::Number(
            f64::from(f32::from_le_bytes(bytes.get(..4)?.try_into().ok()?)) * codec.scale
                + codec.offset,
        ),
    };
    Some(integrations::ObservedCapability {
        name: None,
        kind: codec.kind.clone(),
        value,
        unit: (!codec.unit.is_empty()).then(|| codec.unit.clone()),
        writable: codec.writable,
        options: Vec::new(),
    })
}

pub(crate) fn encode_bluetooth_gatt_value(
    value: &CapabilityValue,
    codec: &config::BluetoothGattCharacteristicConfig,
) -> Option<Vec<u8>> {
    use config::BluetoothGattValueFormat as Format;
    match (&codec.format, value) {
        (Format::Boolean, CapabilityValue::Boolean(value)) => Some(vec![u8::from(*value)]),
        (Format::Utf8, CapabilityValue::Text(value)) => Some(value.as_bytes().to_vec()),
        (format, CapabilityValue::Number(value)) => {
            if codec.scale == 0.0 {
                return None;
            }
            let raw = (value - codec.offset) / codec.scale;
            match format {
                Format::Uint8 => Some(vec![raw.round() as u8]),
                Format::Uint16Le => Some((raw.round() as u16).to_le_bytes().to_vec()),
                Format::Int16Le => Some((raw.round() as i16).to_le_bytes().to_vec()),
                Format::Uint32Le => Some((raw.round() as u32).to_le_bytes().to_vec()),
                Format::Int32Le => Some((raw.round() as i32).to_le_bytes().to_vec()),
                Format::Float32Le => Some((raw as f32).to_le_bytes().to_vec()),
                Format::Boolean | Format::Utf8 => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn bluetooth_gatt_command_key(address: &str, kind: &CapabilityKind) -> String {
    let kind = serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unknown".into());
    format!("{address}:{kind}")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_gatt_environmental_values_decode_to_core_capabilities() {
        let device = config::BluetoothGattDeviceConfig::default();
        let uuid = Uuid::parse_str("00002a6e-0000-1000-8000-00805f9b34fb")
            .expect("standard temperature UUID");
        let codec = bluetooth_gatt_codec(uuid, &device).expect("standard codec");
        let observation = decode_bluetooth_gatt_value(&2_215_i16.to_le_bytes(), &codec)
            .expect("temperature value");
        assert_eq!(observation.kind, CapabilityKind::Temperature);
        assert!(
            observation
                .value
                .number()
                .is_some_and(|value| (value - 22.15).abs() < 1e-9)
        );
        assert_eq!(observation.unit.as_deref(), Some("°C"));
    }

    #[test]
    fn custom_gatt_codec_round_trips_writable_numbers() {
        let codec = config::BluetoothGattCharacteristicConfig {
            uuid: "00000000-0000-0000-0000-000000000001".into(),
            kind: CapabilityKind::Brightness,
            format: config::BluetoothGattValueFormat::Uint16Le,
            scale: 0.1,
            offset: -10.0,
            unit: "%".into(),
            writable: true,
        };
        let bytes = encode_bluetooth_gatt_value(&CapabilityValue::Number(42.0), &codec)
            .expect("encoded GATT value");
        let decoded = decode_bluetooth_gatt_value(&bytes, &codec).expect("decoded GATT value");
        assert_eq!(decoded.value, CapabilityValue::Number(42.0));
        assert!(decoded.writable);
    }
}

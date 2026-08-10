use crate::{automation_runs::persist_platform_now, state_engine::persist_device_timeline, *};

pub(crate) async fn discovered_devices(
    State(s): State<AppState>,
) -> Json<Vec<integrations::DiscoveredDevice>> {
    Json(s.discoveries.read().await.iter().cloned().collect())
}
pub(crate) async fn claim_discovered_device(
    State(s): State<AppState>,
    Json(input): Json<ClaimDeviceInput>,
) -> Result<(StatusCode, Json<Device>), StatusCode> {
    let discovery = {
        let discoveries = s.discoveries.read().await;
        discoveries
            .iter()
            .find(|device| device.address == input.address)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)?
    };
    let name = input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| discovery.name.trim());
    if name.is_empty() || name.len() > 80 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut home = s.home.write().await;
    if home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .any(|device| device.metadata.address.as_deref() == Some(&input.address))
    {
        return Err(StatusCode::CONFLICT);
    }
    let room = home
        .rooms
        .iter_mut()
        .find(|room| room.id == input.room_id)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device_id = Uuid::new_v4();
    let protocol = discovery.protocol.clone();
    let manufacturer = discovery.manufacturer.clone();
    let model = discovery.model.clone();
    let device = Device {
        id: device_id,
        room_id: room.id,
        name: name.into(),
        available: true,
        capabilities: discovery
            .observations
            .into_iter()
            .map(|observation| {
                let state_class = observation
                    .value
                    .number()
                    .map(|_| CapabilityStateClass::Measurement);
                Capability {
                    id: Uuid::new_v4(),
                    name: observation
                        .name
                        .unwrap_or_else(|| capability_display_name(&observation.kind)),
                    kind: observation.kind,
                    writable: observation.writable,
                    unit: observation.unit,
                    value: observation.value,
                    state_class,
                    options: observation.options,
                    constraints: None,
                }
            })
            .collect(),
        metadata: DeviceMetadata {
            protocol: Some(protocol.clone()),
            integration: Some(protocol),
            address: Some(input.address.clone()),
            manufacturer,
            model,
            last_seen: Some(discovery.last_seen),
            energy_role: (discovery.protocol == "unifi").then_some(EnergyRole::Load),
            helper: None,
        },
    };
    room.devices.push(device.clone());
    drop(home);
    s.discoveries
        .write()
        .await
        .retain(|discovered| discovered.address != input.address);
    persist_platform_now(&s).await;
    persist_device_timeline(
        &s,
        DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id: device.id,
            event_type: "device_added".into(),
            capability_id: None,
            capability_name: None,
            value: None,
            source: device
                .metadata
                .integration
                .clone()
                .unwrap_or_else(|| "native_discovery".into()),
            timestamp: Utc::now(),
        },
    )
    .await;
    let _ = s.tx.send(RealtimeEvent::DeviceAdded {
        device: Box::new(device.clone()),
    });
    Ok((StatusCode::CREATED, Json(device)))
}

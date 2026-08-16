use crate::{
    automation_runs::persist_platform_now,
    state::{capability_from_observation, inferred_energy_role},
    state_engine::persist_device_timeline,
    *,
};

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
        .devices()
        .any(|device| device.metadata.address.as_deref() == Some(&input.address))
    {
        return Err(StatusCode::CONFLICT);
    }
    let device_id = Uuid::new_v4();
    let protocol = discovery.protocol.clone();
    let manufacturer = discovery.manufacturer.clone();
    let model = discovery.model.clone();
    let energy_role = inferred_energy_role(&discovery.observations);
    let device = Device {
        id: device_id,
        room_id: input.room_id,
        name: name.into(),
        available: true,
        capabilities: discovery
            .observations
            .iter()
            .map(capability_from_observation)
            .collect(),
        metadata: DeviceMetadata {
            protocol: Some(protocol.clone()),
            integration: Some(protocol),
            address: Some(input.address.clone()),
            manufacturer,
            model,
            last_seen: Some(discovery.last_seen),
            energy_role: energy_role
                .or_else(|| (discovery.protocol == "unifi").then_some(EnergyRole::Load)),
            control_policy: claimed_control_policy(&discovery.protocol),
            helper: None,
            provider: discovery.provider,
        },
    };
    add_claimed_device(&mut home, discovery.scope, device.clone())?;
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

fn claimed_control_policy(protocol: &str) -> Option<DeviceControlPolicy> {
    matches!(protocol, "doorbird" | "ring").then_some(DeviceControlPolicy::Protected)
}

fn add_claimed_device(
    home: &mut Home,
    scope: integrations::DiscoveryScope,
    device: Device,
) -> Result<(), StatusCode> {
    match (scope, device.room_id) {
        (integrations::DiscoveryScope::Home, None) => home.services.push(device),
        (integrations::DiscoveryScope::Room, Some(room_id)) => home
            .rooms
            .iter_mut()
            .find(|room| room.id == room_id)
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?
            .devices
            .push(device),
        _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_discovery_is_added_without_a_room() {
        let mut home = crate::seed::seed().0;
        let mut device = home.rooms[0].devices[0].clone();
        device.id = Uuid::new_v4();
        device.room_id = None;

        add_claimed_device(
            &mut home,
            integrations::DiscoveryScope::Home,
            device.clone(),
        )
        .expect("home-scoped device should be accepted");

        assert_eq!(home.services.last().map(|item| item.id), Some(device.id));
    }

    #[test]
    fn discovery_scope_and_room_must_agree() {
        let mut home = crate::seed::seed().0;
        let device = home.rooms[0].devices[0].clone();

        assert_eq!(
            add_claimed_device(&mut home, integrations::DiscoveryScope::Home, device),
            Err(StatusCode::UNPROCESSABLE_ENTITY)
        );
    }

    #[test]
    fn doorbird_discoveries_are_protected_when_claimed() {
        assert_eq!(
            claimed_control_policy("doorbird"),
            Some(DeviceControlPolicy::Protected)
        );
        assert_eq!(claimed_control_policy("matter"), None);
        assert_eq!(
            claimed_control_policy("ring"),
            Some(DeviceControlPolicy::Protected)
        );
    }
}

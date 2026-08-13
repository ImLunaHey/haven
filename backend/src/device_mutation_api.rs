use crate::{
    activity_runtime::record_activity,
    automation_runs::persist_platform_now,
    state_engine::{apply_event, calculated_helper_updates},
    *,
};

pub(crate) async fn update_device(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDeviceInput>,
) -> Result<Json<Device>, StatusCode> {
    let name = input.name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut home = s.home.write().await;
    let device = if let Some(index) = home.services.iter().position(|device| device.id == id) {
        if input.room_id.is_some() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        home.services[index].name = name.into();
        home.services[index].clone()
    } else {
        update_room_device(&mut home, id, input.room_id, name)?
    };
    drop(home);
    persist_platform_now(&s).await;
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok(Json(device))
}

fn update_room_device(
    home: &mut Home,
    id: Uuid,
    room_id: Option<Uuid>,
    name: &str,
) -> Result<Device, StatusCode> {
    let room_id = room_id.ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    if !home.rooms.iter().any(|room| room.id == room_id) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let source_index = home
        .rooms
        .iter()
        .position(|room| room.devices.iter().any(|device| device.id == id))
        .ok_or(StatusCode::NOT_FOUND)?;
    let device_index = home.rooms[source_index]
        .devices
        .iter()
        .position(|device| device.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let mut device = home.rooms[source_index].devices.remove(device_index);
    device.name = name.into();
    device.room_id = Some(room_id);
    let target = home
        .rooms
        .iter_mut()
        .find(|room| room.id == room_id)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    target.devices.push(device.clone());
    Ok(device)
}

pub(crate) async fn update_device_control_policy(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDeviceControlPolicyInput>,
) -> Result<Json<Device>, StatusCode> {
    let device = {
        let mut home = s.home.write().await;
        let device = home
            .devices_mut()
            .find(|device| device.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        device.metadata.control_policy = Some(input.control_policy);
        device.clone()
    };
    persist_platform_now(&s).await;
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    record_activity(
        &s,
        "device",
        format!("{} control policy changed", device.name),
        "An owner changed how Haven may control this device.".into(),
        match input.control_policy {
            DeviceControlPolicy::Controllable => {
                "Manual controls, scenes, and automations are allowed.".into()
            }
            DeviceControlPolicy::MonitorOnly => {
                "Haven will retain telemetry and reject every outgoing command.".into()
            }
            DeviceControlPolicy::Protected => {
                "Scenes and automations are blocked; explicit owner control remains available."
                    .into()
            }
        },
    )
    .await;
    Ok(Json(device))
}

pub(crate) async fn virtual_device_templates() -> Json<Vec<VirtualDeviceTemplateInfo>> {
    Json(seed::virtual_device_templates())
}

pub(crate) async fn create_virtual_device(
    State(s): State<AppState>,
    Json(input): Json<CreateVirtualDeviceInput>,
) -> Result<(StatusCode, Json<Device>), StatusCode> {
    if input
        .name
        .as_ref()
        .is_some_and(|name| name.trim().is_empty() || name.trim().chars().count() > 80)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let helper = input.helper.unwrap_or_default();
    if !seed::valid_helper_options(input.template, &helper) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut home = s.home.write().await;
    if !home.rooms.iter().any(|room| room.id == input.room_id) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if let Some(source_ids) = helper.source_capability_ids.as_ref() {
        let accepts_boolean = matches!(
            input.template,
            VirtualDeviceTemplate::Group
                | VirtualDeviceTemplate::Bayesian
                | VirtualDeviceTemplate::HistoryStats
                | VirtualDeviceTemplate::Template
                | VirtualDeviceTemplate::Alert
        );
        let valid_ids = home
            .devices()
            .flat_map(|device| &device.capabilities)
            .filter(|capability| {
                capability.value.number().is_some()
                    || (accepts_boolean && capability.value.boolean().is_some())
            })
            .map(|capability| capability.id)
            .collect::<HashSet<_>>();
        if !source_ids.iter().all(|id| valid_ids.contains(id)) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
    }
    if let Some(actuator_id) = helper.actuator_capability_id {
        let valid_actuator =
            home.devices()
                .flat_map(|device| &device.capabilities)
                .any(|capability| {
                    capability.id == actuator_id
                        && capability.writable
                        && capability.value.boolean().is_some()
                });
        if !valid_actuator {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
    }
    let room_names = home.rooms.iter().map(|room| room.name.clone()).collect();
    let mut device = seed::virtual_device(
        input.template,
        input.room_id,
        room_names,
        input.name,
        helper,
    );
    home.rooms
        .iter_mut()
        .find(|room| room.id == input.room_id)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?
        .devices
        .push(device.clone());
    drop(home);
    if let Some(source_id) = device
        .metadata
        .helper
        .as_ref()
        .and_then(|definition| definition.source_capability_ids.first())
        .copied()
    {
        for (device_id, capability_id, value) in calculated_helper_updates(&s, source_id).await {
            apply_event(&s, device_id, capability_id, value, "helper").await?;
        }
        if let Some(updated) = s
            .home
            .read()
            .await
            .devices()
            .find(|candidate| candidate.id == device.id)
            .cloned()
        {
            device = updated;
        }
    } else if let Some(definition) = device.metadata.helper.as_ref()
        && matches!(
            definition.kind,
            HelperKind::TimesOfDay | HelperKind::Workday | HelperKind::Holiday | HelperKind::Random
        )
    {
        let current = s
            .home
            .read()
            .await
            .devices()
            .flat_map(|candidate| &candidate.capabilities)
            .map(|capability| (capability.id, capability.value.clone()))
            .collect::<HashMap<_, _>>();
        if let Some(value) = helpers::evaluate(definition, &current, &HashMap::new())
            && let Some(capability_id) = device.capabilities.first().map(|capability| capability.id)
        {
            apply_event(&s, device.id, capability_id, value.clone(), "helper_clock").await?;
            if let Some(updated) = device
                .capabilities
                .iter_mut()
                .find(|candidate| candidate.id == capability_id)
            {
                updated.value = value;
            }
        }
    }
    persist_platform_now(&s).await;
    let _ = s.tx.send(RealtimeEvent::DeviceAdded {
        device: Box::new(device.clone()),
    });
    if device
        .capabilities
        .iter()
        .any(|capability| capability.kind == CapabilityKind::CameraStream)
    {
        let _ = s.tx.send(RealtimeEvent::CamerasChanged);
    }
    record_activity(
        &s,
        "device",
        format!("{} added", device.name),
        "A virtual test device was added.".into(),
        "It is using the same state and automation pipeline as physical hardware.".into(),
    )
    .await;
    Ok((StatusCode::CREATED, Json(device)))
}

pub(crate) async fn delete_virtual_device(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut home = s.home.write().await;
    let (room_index, device_index) = home
        .rooms
        .iter()
        .enumerate()
        .find_map(|(room_index, room)| {
            room.devices
                .iter()
                .position(|device| device.id == id)
                .map(|device_index| (room_index, device_index))
        })
        .ok_or(StatusCode::NOT_FOUND)?;
    if home.rooms[room_index].devices[device_index]
        .metadata
        .integration
        .as_deref()
        .is_none_or(|integration| !matches!(integration, "virtual" | "helper"))
    {
        return Err(StatusCode::FORBIDDEN);
    }
    let device = home.rooms[room_index].devices.remove(device_index);
    drop(home);
    let ids = std::iter::once(device.id.to_string())
        .chain(
            device
                .capabilities
                .iter()
                .map(|capability| capability.id.to_string()),
        )
        .collect::<Vec<_>>();
    s.scenes
        .write()
        .await
        .iter_mut()
        .for_each(|scene| scene.actions.retain(|action| action.device_id != id));
    s.automations.write().await.retain(|automation| {
        serde_json::to_string(automation)
            .is_ok_and(|document| !ids.iter().any(|id| document.contains(id)))
    });
    s.certifications
        .write()
        .await
        .retain(|certification| certification.device_id != id);
    persist_platform_now(&s).await;
    let _ = s.tx.send(RealtimeEvent::DeviceRemoved { device_id: id });
    if device
        .capabilities
        .iter()
        .any(|capability| capability.kind == CapabilityKind::CameraStream)
    {
        let _ = s.tx.send(RealtimeEvent::CamerasChanged);
    }
    record_activity(
        &s,
        "device",
        format!("{} removed", device.name),
        "A virtual test device was removed.".into(),
        "Related scene actions and automations were cleaned up.".into(),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

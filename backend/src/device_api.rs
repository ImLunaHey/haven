use crate::{activity_runtime::record_activity, automation_runs::persist_platform_now, *};

pub(crate) async fn devices(State(s): State<AppState>) -> Json<Vec<Device>> {
    Json(
        s.home
            .read()
            .await
            .rooms
            .iter()
            .flat_map(|r| r.devices.clone())
            .collect(),
    )
}
pub(crate) async fn device(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Device>, StatusCode> {
    s.home
        .read()
        .await
        .rooms
        .iter()
        .flat_map(|r| &r.devices)
        .find(|d| d.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub(crate) async fn device_detail(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<DeviceDetail>, StatusCode> {
    let (device, room_name) = {
        let home = s.home.read().await;
        home.rooms
            .iter()
            .find_map(|room| {
                room.devices
                    .iter()
                    .find(|device| device.id == id)
                    .cloned()
                    .map(|device| (device, room.name.clone()))
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
    let integration_status = device_integration_status(&s, &device).await;
    let timeout = s.config.load().devices.availability_timeout_seconds;
    let diagnostics =
        build_device_diagnostics(&device, Utc::now(), timeout, integration_status.as_deref());
    let scenes = s.scenes.read().await.clone();
    let scene_ids = related_scene_ids(&device, &scenes);
    let automation_ids = related_automation_ids(
        &device,
        &s.automations.read().await,
        &scene_ids.iter().copied().collect(),
    );
    let events = load_device_timeline(&s, &device).await;
    Ok(Json(DeviceDetail {
        device,
        room_name,
        diagnostics,
        events,
        automation_ids,
        scene_ids,
    }))
}

pub(crate) async fn device_certifications(
    State(state): State<AppState>,
) -> Json<Vec<DeviceCertification>> {
    Json(state.certifications.read().await.iter().cloned().collect())
}

pub(crate) async fn device_certification(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<DeviceCertification>, StatusCode> {
    state
        .certifications
        .read()
        .await
        .iter()
        .find(|certification| certification.device_id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub(crate) async fn run_device_certification(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<DeviceCertification>), StatusCode> {
    let (device, room_name) = {
        let home = state.home.read().await;
        home.rooms
            .iter()
            .find_map(|room| {
                room.devices
                    .iter()
                    .find(|device| device.id == id)
                    .cloned()
                    .map(|device| (device, room.name.clone()))
            })
            .ok_or(StatusCode::NOT_FOUND)?
    };
    let events = load_device_timeline(&state, &device).await;
    let sensor_capability_ids = device
        .capabilities
        .iter()
        .filter(|capability| !capability.writable && capability.value.number().is_some())
        .map(|capability| capability.id)
        .collect::<Vec<_>>();
    let history_exists = if sensor_capability_ids.is_empty() {
        false
    } else if let Some(pool) = &state.pool {
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM sensor_history WHERE capability_id = ANY($1))",
        )
        .bind(&sensor_capability_ids)
        .fetch_one(pool)
        .await
        .unwrap_or(false)
    } else {
        state
            .history
            .read()
            .await
            .iter()
            .any(|point| sensor_capability_ids.contains(&point.capability_id))
    };
    let scenes = state.scenes.read().await.clone();
    let scene_ids = related_scene_ids(&device, &scenes);
    let automation_ids = related_automation_ids(
        &device,
        &state.automations.read().await,
        &scene_ids.iter().copied().collect(),
    );
    let certification = build_device_certification(
        &device,
        room_name,
        &events,
        history_exists,
        !automation_ids.is_empty(),
    );
    {
        let mut certifications = state.certifications.write().await;
        certifications.retain(|existing| existing.device_id != id);
        certifications.push_front(certification.clone());
        certifications.truncate(500);
    }
    persist_platform_now(&state).await;
    record_activity(
        &state,
        "device",
        format!("{} acceptance check completed", device.name),
        "Haven inspected live evidence without changing device state.".into(),
        format!("Result: {:?}.", certification.state),
    )
    .await;
    Ok((StatusCode::CREATED, Json(certification)))
}

fn certification_check(
    id: &str,
    label: &str,
    status: CertificationCheckStatus,
    detail: impl Into<String>,
) -> DeviceCertificationCheck {
    DeviceCertificationCheck {
        id: id.into(),
        label: label.into(),
        status,
        detail: detail.into(),
    }
}

pub(crate) fn build_device_certification(
    device: &Device,
    room_name: String,
    events: &[DeviceTimelineEvent],
    history_exists: bool,
    automated: bool,
) -> DeviceCertification {
    let virtual_device = device.metadata.integration.as_deref() == Some("virtual")
        || device.metadata.protocol.as_deref() == Some("virtual");
    let identity_complete = device.metadata.protocol.is_some()
        && device.metadata.manufacturer.is_some()
        && device.metadata.model.is_some();
    let telemetry_seen = events
        .iter()
        .any(|event| event.event_type == "device_state_changed");
    let writable = device
        .capabilities
        .iter()
        .any(|capability| capability.writable);
    let command_seen = events.iter().any(|event| {
        event.event_type == "device_command_sent"
            || matches!(event.source.as_str(), "api" | "automation" | "scene")
    });
    let sensor = device
        .capabilities
        .iter()
        .any(|capability| !capability.writable && capability.value.number().is_some());
    let firmware = device.capabilities.iter().find_map(|capability| {
        (capability.kind == CapabilityKind::UpdateVersion)
            .then(|| match &capability.value {
                CapabilityValue::Text(value) if !value.trim().is_empty() => Some(value.clone()),
                _ => None,
            })
            .flatten()
    });
    let checks = vec![
        certification_check(
            "identity",
            "Product identity",
            if virtual_device {
                CertificationCheckStatus::NotApplicable
            } else if identity_complete {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if virtual_device {
                "Virtual devices are test fixtures, not hardware models."
            } else if identity_complete {
                "Protocol, manufacturer, and model are known."
            } else {
                "Manufacturer or model identification has not arrived yet."
            },
        ),
        certification_check(
            "availability",
            "Live availability",
            if device.available {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::Blocked
            },
            if device.available {
                "The integration currently reports this device online."
            } else {
                "The device must reconnect before acceptance can complete."
            },
        ),
        certification_check(
            "capabilities",
            "Typed capability model",
            if device.capabilities.is_empty() {
                CertificationCheckStatus::Blocked
            } else {
                CertificationCheckStatus::Passed
            },
            format!(
                "{} typed capabilities are available to the state and automation engines.",
                device.capabilities.len()
            ),
        ),
        certification_check(
            "telemetry",
            "Realtime event path",
            if telemetry_seen {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if telemetry_seen {
                "At least one state event passed through persistence and realtime delivery."
            } else {
                "Waiting for the device to produce its first persisted state event."
            },
        ),
        certification_check(
            "history",
            "History persistence",
            if !sensor {
                CertificationCheckStatus::NotApplicable
            } else if history_exists {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if !sensor {
                "This device has no numeric sensor values that require time-series history."
            } else if history_exists {
                "Numeric telemetry is present in local time-series storage."
            } else {
                "Waiting for the first numeric history sample."
            },
        ),
        certification_check(
            "commands",
            "Command acknowledgement",
            if !writable {
                CertificationCheckStatus::NotApplicable
            } else if command_seen {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if !writable {
                "This is a read-only device."
            } else if command_seen {
                "A command was accepted through Haven's integration boundary."
            } else {
                "Run one safe control or automation action to prove the command path."
            },
        ),
        certification_check(
            "automation",
            "Automated behaviour",
            if automated {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            if automated {
                "At least one automation or coordinated scene uses this device."
            } else {
                "Install a useful automation before treating this device as production-ready."
            },
        ),
        certification_check(
            "firmware",
            "Firmware visibility",
            if virtual_device {
                CertificationCheckStatus::NotApplicable
            } else if firmware.is_some() {
                CertificationCheckStatus::Passed
            } else {
                CertificationCheckStatus::NeedsEvidence
            },
            firmware
                .as_ref()
                .map(|version| format!("Device reports firmware {version}."))
                .unwrap_or_else(|| "The integration has not reported a firmware version.".into()),
        ),
    ];
    let state = if virtual_device {
        DeviceCertificationState::TestOnly
    } else if checks
        .iter()
        .any(|check| check.status == CertificationCheckStatus::Blocked)
    {
        DeviceCertificationState::Blocked
    } else if checks
        .iter()
        .any(|check| check.status == CertificationCheckStatus::NeedsEvidence)
    {
        DeviceCertificationState::NeedsEvidence
    } else {
        DeviceCertificationState::Certified
    };
    DeviceCertification {
        id: Uuid::new_v4(),
        device_id: device.id,
        device_name: device.name.clone(),
        room_name,
        manufacturer: device.metadata.manufacturer.clone(),
        model: device.metadata.model.clone(),
        protocol: device.metadata.protocol.clone(),
        firmware,
        state,
        checks,
        completed_at: Utc::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certification_never_presents_virtual_hardware_as_verified() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.metadata.integration = Some("virtual".into());
        device.metadata.protocol = Some("virtual".into());
        let certification = build_device_certification(&device, "Lounge".into(), &[], false, false);
        assert_eq!(certification.state, DeviceCertificationState::TestOnly);
        assert!(certification.checks.iter().any(|check| {
            check.id == "identity" && check.status == CertificationCheckStatus::NotApplicable
        }));
    }

    #[test]
    fn physical_certification_requires_observed_event_history_and_automation_evidence() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.metadata.integration = Some("matter".into());
        device.metadata.protocol = Some("matter".into());
        device.metadata.manufacturer = Some("Test maker".into());
        device.metadata.model = Some("Test sensor".into());
        let event = DeviceTimelineEvent {
            id: Uuid::new_v4(),
            device_id: device.id,
            event_type: "device_state_changed".into(),
            capability_id: device.capabilities.first().map(|capability| capability.id),
            capability_name: None,
            value: device
                .capabilities
                .first()
                .map(|capability| capability.value.clone()),
            source: "matter".into(),
            timestamp: Utc::now(),
        };
        let certification =
            build_device_certification(&device, "Lounge".into(), &[event], true, true);
        assert_ne!(certification.state, DeviceCertificationState::Blocked);
        assert!(certification.checks.iter().any(|check| {
            check.id == "telemetry" && check.status == CertificationCheckStatus::Passed
        }));
        assert!(certification.checks.iter().any(|check| {
            check.id == "automation" && check.status == CertificationCheckStatus::Passed
        }));
    }
}

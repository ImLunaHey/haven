use crate::*;

pub(crate) async fn device_integration_status(state: &AppState, device: &Device) -> Option<String> {
    match device
        .metadata
        .integration
        .as_deref()
        .or(device.metadata.protocol.as_deref())?
        .to_ascii_lowercase()
        .as_str()
    {
        "bluetooth" | "bthome" => Some(state.bluetooth_status.read().await.clone()),
        "mqtt" | "zigbee2mqtt" => Some(state.mqtt_status.read().await.clone()),
        "zigbee" => Some(state.zigbee.integration_status().await),
        "unifi" => Some(state.unifi_status.read().await.clone()),
        _ => None,
    }
}

pub(crate) fn build_device_diagnostics(
    device: &Device,
    now: chrono::DateTime<Utc>,
    availability_timeout_seconds: i64,
    integration_status: Option<&str>,
) -> Vec<DeviceDiagnostic> {
    let mut diagnostics = Vec::new();
    if !device.available {
        diagnostics.push(DeviceDiagnostic {
            code: "unavailable".into(),
            severity: DeviceDiagnosticSeverity::Critical,
            label: "Device unavailable".into(),
            detail: "Haven is waiting for this device to report again.".into(),
        });
    }
    if crate::availability_runtime::requires_fresh_telemetry(device)
        && let Some(last_seen) = device.metadata.last_seen
    {
        let elapsed = (now - last_seen).num_seconds().max(0);
        if elapsed > availability_timeout_seconds {
            diagnostics.push(DeviceDiagnostic {
                code: "stale".into(),
                severity: if elapsed > availability_timeout_seconds.saturating_mul(3) {
                    DeviceDiagnosticSeverity::Critical
                } else {
                    DeviceDiagnosticSeverity::Warning
                },
                label: "Telemetry is stale".into(),
                detail: format!("No update has arrived for {elapsed} seconds."),
            });
        }
    }
    if integration_status.is_some_and(|status| {
        matches!(
            status.to_ascii_lowercase().as_str(),
            "unavailable" | "disconnected" | "error" | "failed"
        )
    }) {
        diagnostics.push(DeviceDiagnostic {
            code: "integration_unavailable".into(),
            severity: DeviceDiagnosticSeverity::Critical,
            label: "Integration unavailable".into(),
            detail: "The device connection is not currently healthy.".into(),
        });
    }
    for capability in &device.capabilities {
        match (&capability.kind, &capability.value) {
            (CapabilityKind::Battery, CapabilityValue::Number(level)) if *level < 20.0 => {
                diagnostics.push(DeviceDiagnostic {
                    code: "low_battery".into(),
                    severity: if *level < 10.0 {
                        DeviceDiagnosticSeverity::Critical
                    } else {
                        DeviceDiagnosticSeverity::Warning
                    },
                    label: "Battery is low".into(),
                    detail: format!("{} has {:.0}% battery remaining.", device.name, level),
                });
            }
            (CapabilityKind::BatteryLow, CapabilityValue::Boolean(true)) => {
                diagnostics.push(DeviceDiagnostic {
                    code: "low_battery".into(),
                    severity: DeviceDiagnosticSeverity::Warning,
                    label: "Battery is low".into(),
                    detail: "The device has reported a low-battery warning.".into(),
                });
            }
            (CapabilityKind::Connectivity, CapabilityValue::Boolean(false)) => {
                diagnostics.push(DeviceDiagnostic {
                    code: "connectivity".into(),
                    severity: DeviceDiagnosticSeverity::Critical,
                    label: "Connection lost".into(),
                    detail: "The device reports that its network connection is down.".into(),
                });
            }
            (
                CapabilityKind::Smoke
                | CapabilityKind::CarbonMonoxide
                | CapabilityKind::GasDetected
                | CapabilityKind::Problem
                | CapabilityKind::Tamper,
                CapabilityValue::Boolean(true),
            ) => diagnostics.push(DeviceDiagnostic {
                code: format!("{:?}", capability.kind).to_ascii_lowercase(),
                severity: DeviceDiagnosticSeverity::Critical,
                label: format!("{} detected", capability.name),
                detail: format!("{} requires attention now.", device.name),
            }),
            (CapabilityKind::SignalStrength, CapabilityValue::Number(signal))
                if *signal < -75.0 =>
            {
                diagnostics.push(DeviceDiagnostic {
                    code: "weak_signal".into(),
                    severity: if *signal < -90.0 {
                        DeviceDiagnosticSeverity::Critical
                    } else {
                        DeviceDiagnosticSeverity::Warning
                    },
                    label: "Weak signal".into(),
                    detail: format!("Signal strength is {:.0} dBm.", signal),
                });
            }
            _ => {}
        }
    }
    if diagnostics.is_empty() {
        diagnostics.push(DeviceDiagnostic {
            code: "healthy".into(),
            severity: DeviceDiagnosticSeverity::Info,
            label: "Working normally".into(),
            detail: "No device issues are currently detected.".into(),
        });
    }
    diagnostics
}

pub(crate) fn related_scene_ids(device: &Device, scenes: &[Scene]) -> Vec<Uuid> {
    scenes
        .iter()
        .filter(|scene| {
            scene
                .actions
                .iter()
                .any(|action| action.device_id == device.id)
        })
        .map(|scene| scene.id)
        .collect()
}

pub(crate) fn related_automation_ids(
    device: &Device,
    automations: &[Automation],
    device_scene_ids: &HashSet<Uuid>,
) -> Vec<Uuid> {
    let capability_ids = device
        .capabilities
        .iter()
        .map(|capability| capability.id)
        .collect::<HashSet<_>>();
    automations
        .iter()
        .filter(|automation| {
            let trigger_related = match &automation.trigger {
                AutomationTrigger::CapabilityChanged { capability_id }
                | AutomationTrigger::NumericAbove { capability_id, .. }
                | AutomationTrigger::NumericBelow { capability_id, .. }
                | AutomationTrigger::BooleanBecameTrue { capability_id }
                | AutomationTrigger::BooleanBecameFalse { capability_id }
                | AutomationTrigger::EventReceived { capability_id, .. } => {
                    capability_ids.contains(capability_id)
                }
                _ => false,
            };
            let condition_related = automation
                .conditions
                .iter()
                .any(|condition| match condition {
                    AutomationCondition::Comparison { capability_id, .. } => {
                        capability_ids.contains(capability_id)
                    }
                    AutomationCondition::CapabilityComparison {
                        left_capability_id,
                        right_capability_id,
                        ..
                    } => {
                        capability_ids.contains(left_capability_id)
                            || capability_ids.contains(right_capability_id)
                    }
                    AutomationCondition::RoomOccupancy { room_id, .. } => {
                        Some(*room_id) == device.room_id
                    }
                    _ => false,
                });
            let action_related = automation.actions.iter().any(|action| match action {
                AutomationAction::SetCapability { device_id, .. } => *device_id == device.id,
                AutomationAction::ActivateScene { scene_id }
                | AutomationAction::ActivateSceneWithRestore { scene_id, .. } => {
                    device_scene_ids.contains(scene_id)
                }
                _ => false,
            });
            trigger_related || condition_related || action_related
        })
        .map(|automation| automation.id)
        .collect()
}

pub(crate) async fn load_device_timeline(
    state: &AppState,
    device: &Device,
) -> Vec<DeviceTimelineEvent> {
    let capability_names = device
        .capabilities
        .iter()
        .map(|capability| (capability.id, capability.name.clone()))
        .collect::<HashMap<_, _>>();
    if let Some(pool) = &state.pool {
        match sqlx::query_as::<_, StoredDeviceTimelineEvent>(
            "SELECT id,event_type,capability_id,value,source,created_at FROM events WHERE device_id=$1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(device.id)
        .fetch_all(pool)
        .await
        {
            Ok(events) => {
                return events
                    .into_iter()
                    .map(|event| DeviceTimelineEvent {
                        id: event.id,
                        device_id: device.id,
                        event_type: event.event_type,
                        capability_id: event.capability_id,
                        capability_name: event
                            .capability_id
                            .and_then(|id| capability_names.get(&id).cloned()),
                        value: event
                            .value
                            .and_then(|value| serde_json::from_value(value).ok()),
                        source: event.source,
                        timestamp: event.created_at,
                    })
                    .collect();
            }
            Err(error) => tracing::warn!(%error, "device timeline query failed"),
        }
    }
    state
        .device_events
        .read()
        .await
        .iter()
        .rev()
        .filter(|event| event.device_id == device.id)
        .take(50)
        .cloned()
        .map(|mut event| {
            event.capability_name = event
                .capability_id
                .and_then(|id| capability_names.get(&id).cloned());
            event
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_diagnostics_surface_battery_signal_and_safety_issues() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.capabilities.extend([
            Capability {
                id: Uuid::new_v4(),
                kind: CapabilityKind::Battery,
                name: "Battery".into(),
                writable: false,
                unit: Some("%".into()),
                value: CapabilityValue::Number(8.0),
                state_class: Some(CapabilityStateClass::Measurement),
                options: vec![],
                constraints: None,
            },
            Capability {
                id: Uuid::new_v4(),
                kind: CapabilityKind::SignalStrength,
                name: "Signal".into(),
                writable: false,
                unit: Some("dBm".into()),
                value: CapabilityValue::Number(-82.0),
                state_class: Some(CapabilityStateClass::Measurement),
                options: vec![],
                constraints: None,
            },
            Capability {
                id: Uuid::new_v4(),
                kind: CapabilityKind::Smoke,
                name: "Smoke".into(),
                writable: false,
                unit: None,
                value: CapabilityValue::Boolean(true),
                state_class: None,
                options: vec![],
                constraints: None,
            },
        ]);
        let diagnostics = build_device_diagnostics(&device, Utc::now(), 180, Some("connected"));
        assert!(diagnostics.iter().any(|issue| issue.code == "low_battery"));
        assert!(diagnostics.iter().any(|issue| issue.code == "weak_signal"));
        assert!(diagnostics.iter().any(|issue| issue.code == "smoke"));
        assert!(diagnostics.iter().all(|issue| issue.code != "healthy"));
    }

    #[test]
    fn healthy_device_receives_a_quiet_positive_diagnostic() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.available = true;
        device.metadata.last_seen = Some(Utc::now());
        let diagnostics = build_device_diagnostics(&device, Utc::now(), 180, Some("connected"));
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, "healthy");
        assert_eq!(diagnostics[0].severity, DeviceDiagnosticSeverity::Info);
    }

    #[test]
    fn virtual_devices_do_not_report_transport_staleness() {
        let mut device = seed::seed().0.rooms[0].devices[0].clone();
        device.available = true;
        device.metadata.integration = Some("virtual".into());
        device.metadata.last_seen = Some(Utc::now() - chrono::Duration::hours(1));

        let diagnostics = build_device_diagnostics(&device, Utc::now(), 180, None);

        assert!(diagnostics.iter().all(|issue| issue.code != "stale"));
        assert!(diagnostics.iter().any(|issue| issue.code == "healthy"));
    }

    #[test]
    fn device_relationships_include_capability_rules_and_scene_actions() {
        let device = seed::seed().0.rooms[0].devices[0].clone();
        let capability_id = device.capabilities[0].id;
        let scene_id = Uuid::new_v4();
        let scene = Scene {
            id: scene_id,
            name: "Device scene".into(),
            icon: "sparkles".into(),
            actions: vec![SceneAction {
                device_id: device.id,
                capability_id,
                value: device.capabilities[0].value.clone(),
            }],
        };
        let automations = [
            Automation {
                id: Uuid::new_v4(),
                name: "Observe device".into(),
                enabled: true,
                trigger: AutomationTrigger::CapabilityChanged { capability_id },
                conditions: vec![],
                actions: vec![],
                cooldown_seconds: 30,
                policy: AutomationPolicy::default(),
                last_run: None,
            },
            Automation {
                id: Uuid::new_v4(),
                name: "Run scene".into(),
                enabled: true,
                trigger: AutomationTrigger::Manual,
                conditions: vec![],
                actions: vec![AutomationAction::ActivateScene { scene_id }],
                cooldown_seconds: 30,
                policy: AutomationPolicy::default(),
                last_run: None,
            },
        ];
        let scene_ids = related_scene_ids(&device, &[scene]);
        let automation_ids =
            related_automation_ids(&device, &automations, &scene_ids.iter().copied().collect());
        assert_eq!(scene_ids, vec![scene_id]);
        assert_eq!(automation_ids.len(), 2);
    }
}

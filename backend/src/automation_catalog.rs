use crate::{activity_runtime::record_activity, automation_runs::persist_platform_now, *};

pub(crate) async fn device_automation_suggestions(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<AutomationSuggestion>>, StatusCode> {
    let home = state.home.read().await;
    if !home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .any(|device| device.id == id)
    {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(automation_suggestions_for_device(&home, id)))
}

fn automation_pack_metadata(id: &str) -> Option<(&'static str, &'static str)> {
    match id {
        "bathroom_ventilation" => Some((
            "Bathroom ventilation",
            "Dry the bathroom automatically with humidity confirmation, hysteresis, and cooldown protection.",
        )),
        "laundry_finished" => Some((
            "Laundry finished",
            "Notify after washing-machine power falls back to idle following a real active cycle.",
        )),
        "leak_response" => Some((
            "Leak response",
            "Raise a persistent safety notification from every connected water sensor.",
        )),
        "adaptive_lighting" => Some((
            "Adaptive evening lighting",
            "Use presence, darkness, and sunset context to bring on restrained lounge lighting.",
        )),
        "away_shutdown" => Some((
            "Away shutdown",
            "Turn off non-essential lighting when the household becomes confidently empty.",
        )),
        "good_night" => Some((
            "Good Night",
            "Apply the Good Night scene when Haven enters Night mode.",
        )),
        "outside_air" => Some((
            "Outside-air advice",
            "Suggest opening windows only when the lounge is warm and outside is meaningfully cooler.",
        )),
        _ => None,
    }
}

pub(crate) async fn automation_packs(State(state): State<AppState>) -> Json<Vec<AutomationPack>> {
    let home = state.home.read().await.clone();
    let scenes = state.scenes.read().await.clone();
    let automations = state.automations.read().await.clone();
    Json(
        [
            "bathroom_ventilation",
            "laundry_finished",
            "leak_response",
            "adaptive_lighting",
            "away_shutdown",
            "good_night",
            "outside_air",
        ]
        .into_iter()
        .map(|id| {
            let (name, description) = automation_pack_metadata(id).unwrap_or((id, id));
            match automation_pack_inputs(&home, &scenes, id) {
                Ok(inputs) => {
                    let installed = inputs.iter().all(|input| {
                        automations
                            .iter()
                            .any(|automation| automation.name == input.name)
                    });
                    AutomationPack {
                        id: id.into(),
                        name: name.into(),
                        description: description.into(),
                        state: if installed {
                            AutomationPackState::Installed
                        } else {
                            AutomationPackState::Ready
                        },
                        automation_count: inputs.len(),
                        missing_requirements: vec![],
                    }
                }
                Err(missing_requirements) => AutomationPack {
                    id: id.into(),
                    name: name.into(),
                    description: description.into(),
                    state: AutomationPackState::MissingRequirements,
                    automation_count: 0,
                    missing_requirements,
                },
            }
        })
        .collect(),
    )
}

pub(crate) async fn install_automation_pack(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<Vec<Automation>>), (StatusCode, String)> {
    if automation_pack_metadata(&id).is_none() {
        return Err((StatusCode::NOT_FOUND, "Unknown automation pack.".into()));
    }
    let inputs = {
        let home = state.home.read().await;
        let scenes = state.scenes.read().await;
        automation_pack_inputs(&home, &scenes, &id).map_err(|missing| {
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("Missing: {}", missing.join(", ")),
            )
        })?
    };
    for input in &inputs {
        validate_automation(&state, input)
            .await
            .map_err(|status| (status, "Generated automation did not validate.".into()))?;
    }
    let names = inputs
        .iter()
        .map(|input| input.name.clone())
        .collect::<HashSet<_>>();
    let created = inputs
        .into_iter()
        .map(automation_from_input)
        .collect::<Vec<_>>();
    let mut automations = state.automations.write().await;
    automations.retain(|automation| !names.contains(&automation.name));
    automations.extend(created.iter().cloned());
    drop(automations);
    persist_platform_now(&state).await;
    let _ = state.tx.send(RealtimeEvent::HomeStructureChanged);
    record_activity(
        &state,
        "automation",
        format!(
            "{} installed",
            automation_pack_metadata(&id).map_or(&*id, |value| value.0)
        ),
        "You selected a capability-aware household automation pack.".into(),
        format!("Haven installed {} active rules.", created.len()),
    )
    .await;
    Ok((StatusCode::CREATED, Json(created)))
}

fn automation_pack_inputs(
    home: &Home,
    scenes: &[Scene],
    id: &str,
) -> Result<Vec<AutomationInput>, Vec<String>> {
    let policy = |for_seconds, hysteresis| AutomationPolicy {
        for_seconds,
        hysteresis,
        ..AutomationPolicy::default()
    };
    let room_named = |needle: &str| {
        home.rooms
            .iter()
            .find(|room| room.name.to_ascii_lowercase().contains(needle))
    };
    match id {
        "bathroom_ventilation" => {
            let room = room_named("bathroom").ok_or_else(|| vec!["Bathroom room".into()])?;
            let humidity_device = room
                .devices
                .iter()
                .find(|device| {
                    device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::Humidity)
                })
                .ok_or_else(|| vec!["Bathroom humidity sensor".into()])?;
            automation_inputs_for_device(home, humidity_device.id, "humidity_fan")
                .ok_or_else(|| vec!["Writable bathroom fan".into()])
        }
        "laundry_finished" => {
            let room = room_named("laundry").ok_or_else(|| vec!["Laundry room".into()])?;
            let (device, power) = room
                .devices
                .iter()
                .find_map(|device| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| {
                            capability.kind == CapabilityKind::Power
                                && capability.value.number().is_some()
                        })
                        .map(|capability| (device, capability))
                })
                .ok_or_else(|| vec!["Laundry power monitor".into()])?;
            Ok(vec![AutomationInput {
                name: format!("Notify when {} finishes", device.name),
                enabled: true,
                trigger: AutomationTrigger::NumericBelow {
                    capability_id: power.id,
                    value: 5.0,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    title: Some("Laundry finished".into()),
                    message: "The laundry cycle has finished.".into(),
                    priority: None,
                }],
                cooldown_seconds: 1_800,
                policy: policy(120, 3.0),
            }])
        }
        "leak_response" => {
            let rules = home
                .rooms
                .iter()
                .flat_map(|room| {
                    room.devices.iter().flat_map(move |device| {
                        device.capabilities.iter().filter_map(move |capability| {
                            if matches!(capability.kind, CapabilityKind::MoistureDetected) {
                                Some(AutomationInput {
                                    name: format!("Urgent leak alert from {}", device.name),
                                    enabled: true,
                                    trigger: AutomationTrigger::BooleanBecameTrue {
                                        capability_id: capability.id,
                                    },
                                    conditions: vec![],
                                    actions: vec![AutomationAction::CreateNotification {
                                        title: Some("Water leak detected".into()),
                                        message: format!(
                                            "Water leak detected by {} in {}.",
                                            device.name, room.name
                                        ),
                                        priority: Some(NotificationPriority::Critical),
                                    }],
                                    cooldown_seconds: 60,
                                    policy: AutomationPolicy::default(),
                                })
                            } else {
                                None
                            }
                        })
                    })
                })
                .collect::<Vec<_>>();
            (!rules.is_empty())
                .then_some(rules)
                .ok_or_else(|| vec!["At least one water-leak sensor".into()])
        }
        "adaptive_lighting" => {
            let room = room_named("lounge")
                .or_else(|| room_named("living"))
                .ok_or_else(|| vec!["Lounge room".into()])?;
            let presence = room
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| {
                    matches!(
                        capability.kind,
                        CapabilityKind::Occupancy
                            | CapabilityKind::Presence
                            | CapabilityKind::Motion
                    ) && capability.value.boolean().is_some()
                })
                .ok_or_else(|| vec!["Lounge presence sensor".into()])?;
            let illuminance = room
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| {
                    capability.kind == CapabilityKind::Illuminance
                        && capability.value.number().is_some()
                })
                .ok_or_else(|| vec!["Lounge illuminance sensor".into()])?;
            let actions =
                room.devices
                    .iter()
                    .flat_map(|device| {
                        device.capabilities.iter().filter_map(move |capability| {
                            match capability.kind {
                                CapabilityKind::Switch
                                    if capability.writable
                                        && device
                                            .metadata
                                            .control_policy()
                                            .allows_automatic_control()
                                        && ["light", "lamp", "backlight"].iter().any(|word| {
                                            device.name.to_ascii_lowercase().contains(word)
                                        }) =>
                                {
                                    Some(AutomationAction::SetCapability {
                                        device_id: device.id,
                                        capability_id: capability.id,
                                        value: CapabilityValue::Boolean(true),
                                    })
                                }
                                CapabilityKind::Brightness
                                    if capability.writable
                                        && device
                                            .metadata
                                            .control_policy()
                                            .allows_automatic_control() =>
                                {
                                    Some(AutomationAction::SetCapability {
                                        device_id: device.id,
                                        capability_id: capability.id,
                                        value: CapabilityValue::Number(35.0),
                                    })
                                }
                                _ => None,
                            }
                        })
                    })
                    .collect::<Vec<_>>();
            if actions.is_empty() {
                return Err(vec!["Writable lounge light".into()]);
            }
            Ok(vec![AutomationInput {
                name: "Adaptive lounge lighting".into(),
                enabled: true,
                trigger: AutomationTrigger::BooleanBecameTrue {
                    capability_id: presence.id,
                },
                conditions: vec![
                    AutomationCondition::Comparison {
                        capability_id: illuminance.id,
                        operator: ComparisonOperator::LessThan,
                        value: CapabilityValue::Number(50.0),
                    },
                    AutomationCondition::SunBelowHorizon {
                        offset_minutes: -30,
                    },
                ],
                actions,
                cooldown_seconds: 60,
                policy: AutomationPolicy::default(),
            }])
        }
        "away_shutdown" => {
            let actions = home
                .rooms
                .iter()
                .flat_map(|room| room.devices.iter())
                .filter(|device| {
                    device.metadata.control_policy().allows_automatic_control()
                        && ["light", "lamp", "backlight"]
                            .iter()
                            .any(|word| device.name.to_ascii_lowercase().contains(word))
                })
                .filter_map(|device| {
                    device
                        .capabilities
                        .iter()
                        .find(|capability| {
                            capability.kind == CapabilityKind::Switch && capability.writable
                        })
                        .map(|capability| AutomationAction::SetCapability {
                            device_id: device.id,
                            capability_id: capability.id,
                            value: CapabilityValue::Boolean(false),
                        })
                })
                .collect::<Vec<_>>();
            if actions.is_empty() {
                return Err(vec!["At least one writable light".into()]);
            }
            Ok(vec![AutomationInput {
                name: "Away shutdown".into(),
                enabled: true,
                trigger: AutomationTrigger::HouseholdModeChanged {
                    mode: HouseholdMode::Away,
                },
                conditions: vec![],
                actions,
                cooldown_seconds: 0,
                policy: AutomationPolicy::default(),
            }])
        }
        "good_night" => {
            let scene = scenes
                .iter()
                .find(|scene| scene.name.eq_ignore_ascii_case("Good Night"))
                .ok_or_else(|| vec!["Good Night scene".into()])?;
            Ok(vec![AutomationInput {
                name: "Automatic Good Night".into(),
                enabled: true,
                trigger: AutomationTrigger::HouseholdModeChanged {
                    mode: HouseholdMode::Night,
                },
                conditions: vec![],
                actions: vec![AutomationAction::ActivateScene { scene_id: scene.id }],
                cooldown_seconds: 0,
                policy: AutomationPolicy::default(),
            }])
        }
        "outside_air" => {
            let lounge = room_named("lounge")
                .or_else(|| room_named("living"))
                .ok_or_else(|| vec!["Lounge room".into()])?;
            let outside = room_named("outside").ok_or_else(|| vec!["Outside room".into()])?;
            let inside_temperature = lounge
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| capability.kind == CapabilityKind::Temperature)
                .ok_or_else(|| vec!["Lounge temperature sensor".into()])?;
            let outside_temperature = outside
                .devices
                .iter()
                .flat_map(|device| &device.capabilities)
                .find(|capability| capability.kind == CapabilityKind::Temperature)
                .ok_or_else(|| vec!["Outside temperature sensor".into()])?;
            Ok(vec![AutomationInput {
                name: "Outside-air advice".into(),
                enabled: true,
                trigger: AutomationTrigger::NumericAbove {
                    capability_id: inside_temperature.id,
                    value: 24.0,
                },
                conditions: vec![AutomationCondition::CapabilityComparison {
                    left_capability_id: outside_temperature.id,
                    operator: ComparisonOperator::LessThan,
                    right_capability_id: inside_temperature.id,
                    margin: 2.0,
                }],
                actions: vec![AutomationAction::CreateNotification {
                    title: Some("Cooler outside".into()),
                    message: "It is at least 2°C cooler outside. Consider opening the windows."
                        .into(),
                    priority: None,
                }],
                cooldown_seconds: 1_800,
                policy: policy(300, 0.5),
            }])
        }
        _ => Err(vec!["Known automation pack".into()]),
    }
}

pub(crate) async fn install_device_automation_suggestion(
    State(state): State<AppState>,
    Path((id, key)): Path<(Uuid, String)>,
) -> Result<(StatusCode, Json<Vec<Automation>>), StatusCode> {
    let inputs = {
        let home = state.home.read().await;
        automation_inputs_for_device(&home, id, &key).ok_or(StatusCode::NOT_FOUND)?
    };
    for input in &inputs {
        validate_automation(&state, input).await?;
    }
    let names = inputs
        .iter()
        .map(|input| input.name.clone())
        .collect::<HashSet<_>>();
    let created = inputs
        .into_iter()
        .map(automation_from_input)
        .collect::<Vec<_>>();
    let mut automations = state.automations.write().await;
    automations.retain(|automation| !names.contains(&automation.name));
    automations.extend(created.iter().cloned());
    drop(automations);
    let _ = state.tx.send(RealtimeEvent::HomeStructureChanged);
    record_activity(
        &state,
        "automation",
        "A device is now automated".into(),
        "You accepted a capability-aware suggestion during setup.".into(),
        format!("Haven installed {} active rule(s).", created.len()),
    )
    .await;
    Ok((StatusCode::CREATED, Json(created)))
}

fn automation_suggestions_for_device(home: &Home, device_id: Uuid) -> Vec<AutomationSuggestion> {
    [
        ("humidity_fan", "Control a nearby fan", "Run the room fan when humidity is high, then stop it after the room dries."),
        ("occupancy_lights", "Turn lights off automatically", "After the room is empty for five minutes, turn off its lights and lamps."),
        ("contact_alert", "Alert when opened", "Create a local notification whenever this door or window opens."),
        ("low_battery", "Warn before the battery runs out", "Create a notification when this device falls below 20% battery."),
        ("temperature_comfort", "Watch for an overheating room", "Notify you when this room stays above 24°C so you can act before it becomes uncomfortable."),
    ]
    .into_iter()
    .filter_map(|(key, title, description)| {
        automation_inputs_for_device(home, device_id, key).map(|automations| AutomationSuggestion {
            key: key.into(),
            title: title.into(),
            description: description.into(),
            automation_count: automations.len(),
        })
    })
    .collect()
}

fn automation_inputs_for_device(
    home: &Home,
    device_id: Uuid,
    key: &str,
) -> Option<Vec<AutomationInput>> {
    let room = home
        .rooms
        .iter()
        .find(|room| room.devices.iter().any(|device| device.id == device_id))?;
    let device = room.devices.iter().find(|device| device.id == device_id)?;
    let policy = |for_seconds, hysteresis| AutomationPolicy {
        for_seconds,
        hysteresis,
        ..AutomationPolicy::default()
    };
    match key {
        "humidity_fan" => {
            let humidity = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Humidity)?;
            let (fan, fan_capability) = room.devices.iter().find_map(|candidate| {
                if !candidate
                    .metadata
                    .control_policy()
                    .allows_automatic_control()
                {
                    return None;
                }
                candidate
                    .capabilities
                    .iter()
                    .find(|capability| {
                        capability.kind == CapabilityKind::Fan && capability.writable
                    })
                    .map(|capability| (candidate, capability))
            })?;
            Some(vec![
                AutomationInput {
                    name: format!("{} fan on when humidity is high", room.name),
                    enabled: true,
                    trigger: AutomationTrigger::NumericAbove {
                        capability_id: humidity.id,
                        value: 70.0,
                    },
                    conditions: vec![],
                    actions: vec![AutomationAction::SetCapability {
                        device_id: fan.id,
                        capability_id: fan_capability.id,
                        value: CapabilityValue::Boolean(true),
                    }],
                    cooldown_seconds: 300,
                    policy: policy(60, 3.0),
                },
                AutomationInput {
                    name: format!("{} fan off when humidity recovers", room.name),
                    enabled: true,
                    trigger: AutomationTrigger::NumericBelow {
                        capability_id: humidity.id,
                        value: 60.0,
                    },
                    conditions: vec![],
                    actions: vec![AutomationAction::SetCapability {
                        device_id: fan.id,
                        capability_id: fan_capability.id,
                        value: CapabilityValue::Boolean(false),
                    }],
                    cooldown_seconds: 300,
                    policy: policy(60, 3.0),
                },
            ])
        }
        "occupancy_lights" => {
            let occupancy = device.capabilities.iter().find(|capability| {
                matches!(
                    capability.kind,
                    CapabilityKind::Occupancy | CapabilityKind::Presence | CapabilityKind::Motion
                )
            })?;
            let actions = room
                .devices
                .iter()
                .filter(|candidate| {
                    candidate
                        .metadata
                        .control_policy()
                        .allows_automatic_control()
                        && (candidate
                            .capabilities
                            .iter()
                            .any(|capability| capability.kind == CapabilityKind::Brightness)
                            || ["light", "lamp", "backlight"]
                                .iter()
                                .any(|word| candidate.name.to_ascii_lowercase().contains(word)))
                })
                .filter_map(|candidate| {
                    candidate
                        .capabilities
                        .iter()
                        .find(|capability| {
                            capability.kind == CapabilityKind::Switch && capability.writable
                        })
                        .map(|capability| AutomationAction::SetCapability {
                            device_id: candidate.id,
                            capability_id: capability.id,
                            value: CapabilityValue::Boolean(false),
                        })
                })
                .collect::<Vec<_>>();
            (!actions.is_empty()).then(|| {
                vec![AutomationInput {
                    name: format!("{} lights off when the room is empty", room.name),
                    enabled: true,
                    trigger: AutomationTrigger::BooleanBecameFalse {
                        capability_id: occupancy.id,
                    },
                    conditions: vec![],
                    actions,
                    cooldown_seconds: 300,
                    policy: policy(300, 0.0),
                }]
            })
        }
        "contact_alert" => {
            let contact = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Contact)?;
            Some(vec![AutomationInput {
                name: format!("Notify when {} opens", device.name),
                enabled: true,
                trigger: AutomationTrigger::BooleanBecameTrue {
                    capability_id: contact.id,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    title: Some(format!("{} opened", device.name)),
                    message: format!("{} opened in {}.", device.name, room.name),
                    priority: None,
                }],
                cooldown_seconds: 30,
                policy: policy(0, 0.0),
            }])
        }
        "low_battery" => {
            let battery = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Battery)?;
            Some(vec![AutomationInput {
                name: format!("Warn when {} battery is low", device.name),
                enabled: true,
                trigger: AutomationTrigger::NumericBelow {
                    capability_id: battery.id,
                    value: 20.0,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    title: Some("Battery low".into()),
                    message: format!("{} in {} needs a new battery.", device.name, room.name),
                    priority: Some(NotificationPriority::High),
                }],
                cooldown_seconds: 86_400,
                policy: policy(300, 5.0),
            }])
        }
        "temperature_comfort" => {
            let temperature = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Temperature)?;
            Some(vec![AutomationInput {
                name: format!("Notify when {} gets too warm", room.name),
                enabled: true,
                trigger: AutomationTrigger::NumericAbove {
                    capability_id: temperature.id,
                    value: 24.0,
                },
                conditions: vec![],
                actions: vec![AutomationAction::CreateNotification {
                    title: Some(format!("{} is warm", room.name)),
                    message: format!("{} has stayed above 24°C.", room.name),
                    priority: None,
                }],
                cooldown_seconds: 3_600,
                policy: policy(600, 1.0),
            }])
        }
        _ => None,
    }
}

pub(crate) fn automation_from_input(input: AutomationInput) -> Automation {
    Automation {
        id: Uuid::new_v4(),
        name: input.name,
        enabled: input.enabled,
        trigger: input.trigger,
        conditions: input.conditions,
        actions: input.actions,
        cooldown_seconds: input.cooldown_seconds,
        policy: input.policy,
        last_run: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn humidity_sensor_suggests_real_two_way_fan_automation() {
        let home = seed::seed().0;
        let humidity_device = home
            .rooms
            .iter()
            .find(|room| room.name == "Bathroom")
            .and_then(|room| {
                room.devices.iter().find(|device| {
                    device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::Humidity)
                })
            })
            .expect("bathroom humidity sensor");
        let suggestions = automation_suggestions_for_device(&home, humidity_device.id);
        assert!(
            suggestions
                .iter()
                .any(|suggestion| suggestion.key == "humidity_fan")
        );
        let automations = automation_inputs_for_device(&home, humidity_device.id, "humidity_fan")
            .expect("humidity fan rules");
        assert_eq!(automations.len(), 2);
        assert!(matches!(
            automations[0].trigger,
            AutomationTrigger::NumericAbove { value: 70.0, .. }
        ));
        assert!(matches!(
            automations[1].trigger,
            AutomationTrigger::NumericBelow { value: 60.0, .. }
        ));
    }

    #[test]
    fn irrelevant_device_does_not_receive_unsafe_automation_suggestions() {
        let home = seed::seed().0;
        let device = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.capabilities.is_empty())
            .map(|device| device.id)
            .unwrap_or_else(Uuid::new_v4);
        assert!(automation_suggestions_for_device(&home, device).is_empty());
    }

    #[test]
    fn automation_packs_install_only_when_real_capability_requirements_exist() {
        let (home, scenes, _) = seed::seed();
        let bathroom = automation_pack_inputs(&home, &scenes, "bathroom_ventilation")
            .expect("seed bathroom has humidity and fan capabilities");
        assert_eq!(bathroom.len(), 2);
        assert!(automation_pack_inputs(&home, &scenes, "away_shutdown").is_ok());
        assert!(automation_pack_inputs(&home, &scenes, "outside_air").is_ok());
        assert!(automation_pack_inputs(&home, &scenes, "leak_response").is_err());
        assert!(automation_pack_inputs(&home, &scenes, "laundry_finished").is_err());
    }
}

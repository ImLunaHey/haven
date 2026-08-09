use crate::domain::*;
use uuid::Uuid;

fn cap(
    kind: CapabilityKind,
    name: &str,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
) -> Capability {
    Capability {
        id: Uuid::new_v4(),
        kind,
        name: name.into(),
        writable,
        unit: unit.map(str::to_string),
        value,
        state_class: None,
        options: vec![],
    }
}

fn selectable_cap(
    kind: CapabilityKind,
    name: &str,
    value: CapabilityValue,
    options: &[&str],
) -> Capability {
    Capability {
        options: options.iter().map(|option| (*option).to_string()).collect(),
        ..cap(kind, name, value, None, true)
    }
}
fn sensor(room: Uuid, name: &str, kind: CapabilityKind, value: f64, unit: &str) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: room,
        name: name.into(),
        available: true,
        capabilities: vec![cap(
            kind,
            name,
            CapabilityValue::Number(value),
            Some(unit),
            false,
        )],
        metadata: DeviceMetadata::default(),
    }
}
fn light(room: Uuid, name: &str) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: room,
        name: name.into(),
        available: true,
        capabilities: vec![
            cap(
                CapabilityKind::Switch,
                "Power",
                CapabilityValue::Boolean(false),
                None,
                true,
            ),
            cap(
                CapabilityKind::Brightness,
                "Brightness",
                CapabilityValue::Number(0.0),
                Some("%"),
                true,
            ),
            cap(
                CapabilityKind::Power,
                "Power draw",
                CapabilityValue::Number(0.3),
                Some("W"),
                false,
            ),
        ],
        metadata: DeviceMetadata {
            energy_role: Some(EnergyRole::Load),
            ..DeviceMetadata::default()
        },
    }
}
fn presence(room: Uuid) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: room,
        name: "Presence".into(),
        available: true,
        capabilities: vec![cap(
            CapabilityKind::Occupancy,
            "Occupancy",
            CapabilityValue::Boolean(false),
            None,
            false,
        )],
        metadata: DeviceMetadata::default(),
    }
}
fn position_device(room: Uuid, name: &str, kind: CapabilityKind, value: f64) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: room,
        name: name.into(),
        available: true,
        capabilities: vec![cap(
            kind,
            "Position",
            CapabilityValue::Number(value),
            Some("%"),
            true,
        )],
        metadata: DeviceMetadata::default(),
    }
}
pub fn seed() -> (Home, Vec<Scene>, Vec<Automation>) {
    let apartment_area_id = Uuid::new_v4();
    let exterior_area_id = Uuid::new_v4();
    let mut rooms = vec![];
    for (name, temp, hum) in [
        ("Lounge", 22.1, 46.0),
        ("Kitchen", 21.3, 50.0),
        ("Bedroom", 20.8, 43.0),
        ("Office", 22.4, 40.0),
        ("Bathroom", 23.1, 55.0),
        ("Outside", 14.8, 64.0),
    ] {
        let id = Uuid::new_v4();
        let mut devices = vec![
            sensor(id, "Temperature", CapabilityKind::Temperature, temp, "°C"),
            sensor(id, "Humidity", CapabilityKind::Humidity, hum, "%"),
        ];
        if name != "Outside" {
            devices.push(light(
                id,
                if name == "Lounge" {
                    "Ceiling Lights"
                } else {
                    "Lights"
                },
            ));
            devices.push(presence(id));
            devices.push(Device {
                id: Uuid::new_v4(),
                room_id: id,
                name: "Climate".into(),
                available: true,
                capabilities: vec![cap(
                    CapabilityKind::TargetTemperature,
                    "Target temperature",
                    CapabilityValue::Number(if name == "Bedroom" { 19.0 } else { 21.0 }),
                    Some("°C"),
                    true,
                )],
                metadata: DeviceMetadata::default(),
            });
        }
        if name == "Lounge" {
            devices.push(light(id, "Floor Lamp"));
            devices.push(light(id, "TV Backlight"));
            devices.push(Device {
                id: Uuid::new_v4(),
                room_id: id,
                name: "Energy Monitor".into(),
                available: true,
                capabilities: vec![
                    cap(
                        CapabilityKind::Power,
                        "Live power",
                        CapabilityValue::Number(2.4),
                        Some("kW"),
                        false,
                    ),
                    cap(
                        CapabilityKind::Energy,
                        "Energy today",
                        CapabilityValue::Number(4.82),
                        Some("kWh"),
                        false,
                    ),
                ],
                metadata: DeviceMetadata {
                    energy_role: Some(EnergyRole::Grid),
                    ..DeviceMetadata::default()
                },
            });
            devices.push(Device {
                id: Uuid::new_v4(),
                room_id: id,
                name: "Doorbell".into(),
                available: true,
                capabilities: vec![cap(
                    CapabilityKind::ButtonEvent,
                    "Button event",
                    CapabilityValue::Text("idle".into()),
                    None,
                    false,
                )],
                metadata: DeviceMetadata::default(),
            });
            devices.push(Device {
                id: Uuid::new_v4(),
                room_id: id,
                name: "Robot Cleaner".into(),
                available: true,
                capabilities: vec![
                    cap(
                        CapabilityKind::VacuumState,
                        "Activity",
                        CapabilityValue::Text("docked".into()),
                        None,
                        false,
                    ),
                    selectable_cap(
                        CapabilityKind::VacuumCommand,
                        "Cleaning command",
                        CapabilityValue::Text("start".into()),
                        &[
                            "start",
                            "pause",
                            "stop",
                            "return_home",
                            "clean_spot",
                            "locate",
                        ],
                    ),
                    selectable_cap(
                        CapabilityKind::VacuumFanSpeed,
                        "Cleaning power",
                        CapabilityValue::Text("balanced".into()),
                        &["quiet", "balanced", "turbo", "max"],
                    ),
                    Capability {
                        options: ["Lounge", "Kitchen", "Bedroom", "Office", "Bathroom"]
                            .into_iter()
                            .map(str::to_string)
                            .collect(),
                        ..cap(
                            CapabilityKind::VacuumAreas,
                            "Clean rooms",
                            CapabilityValue::TextList(vec!["Lounge".into()]),
                            None,
                            true,
                        )
                    },
                    cap(
                        CapabilityKind::Battery,
                        "Charge",
                        CapabilityValue::Number(86.0),
                        Some("%"),
                        false,
                    ),
                ],
                metadata: DeviceMetadata {
                    protocol: Some("simulation".into()),
                    integration: Some("simulation".into()),
                    manufacturer: Some("Haven Labs".into()),
                    model: Some("Orbit".into()),
                    ..DeviceMetadata::default()
                },
            });
            devices.push(Device {
                id: Uuid::new_v4(),
                room_id: id,
                name: "Front Door".into(),
                available: true,
                capabilities: vec![cap(
                    CapabilityKind::Lock,
                    "Locked",
                    CapabilityValue::Boolean(true),
                    None,
                    true,
                )],
                metadata: DeviceMetadata::default(),
            });
        }
        if name == "Bedroom" {
            devices.push(position_device(
                id,
                "Blinds",
                CapabilityKind::CoverPosition,
                100.0,
            ));
        }
        if name == "Kitchen" {
            devices.push(position_device(
                id,
                "Water Valve",
                CapabilityKind::ValvePosition,
                100.0,
            ));
        }
        if name == "Bathroom" || name == "Lounge" {
            devices.push(Device {
                id: Uuid::new_v4(),
                room_id: id,
                name: "Fan".into(),
                available: true,
                capabilities: vec![
                    cap(
                        CapabilityKind::Fan,
                        "Fan",
                        CapabilityValue::Boolean(false),
                        None,
                        true,
                    ),
                    cap(
                        CapabilityKind::Power,
                        "Power draw",
                        CapabilityValue::Number(0.4),
                        Some("W"),
                        false,
                    ),
                ],
                metadata: DeviceMetadata {
                    energy_role: Some(EnergyRole::Load),
                    ..DeviceMetadata::default()
                },
            });
        }
        if name == "Outside" {
            devices.push(Device {
                id: Uuid::new_v4(),
                room_id: id,
                name: "Robot Mower".into(),
                available: true,
                capabilities: vec![
                    cap(
                        CapabilityKind::LawnMowerState,
                        "Activity",
                        CapabilityValue::Text("docked".into()),
                        None,
                        false,
                    ),
                    selectable_cap(
                        CapabilityKind::LawnMowerCommand,
                        "Mowing command",
                        CapabilityValue::Text("start_mowing".into()),
                        &["start_mowing", "pause", "dock"],
                    ),
                    cap(
                        CapabilityKind::Battery,
                        "Charge",
                        CapabilityValue::Number(92.0),
                        Some("%"),
                        false,
                    ),
                ],
                metadata: DeviceMetadata {
                    protocol: Some("simulation".into()),
                    integration: Some("simulation".into()),
                    manufacturer: Some("Haven Labs".into()),
                    model: Some("Meadow".into()),
                    ..DeviceMetadata::default()
                },
            });
        }
        rooms.push(Room {
            id,
            area_id: Some(if name == "Outside" {
                exterior_area_id
            } else {
                apartment_area_id
            }),
            name: name.into(),
            devices,
        });
    }
    let home = Home {
        id: Uuid::new_v4(),
        name: "My Home".into(),
        areas: vec![
            Area {
                id: apartment_area_id,
                name: "Apartment".into(),
            },
            Area {
                id: exterior_area_id,
                name: "Exterior".into(),
            },
        ],
        rooms,
    };
    let find = |room: &str, device: &str, kind: fn(&CapabilityKind) -> bool| {
        let d = home
            .rooms
            .iter()
            .find(|r| r.name == room)
            .unwrap()
            .devices
            .iter()
            .find(|d| d.name == device)
            .unwrap();
        (
            d.id,
            d.capabilities.iter().find(|c| kind(&c.kind)).unwrap().id,
        )
    };
    let (floor, floor_b) = find("Lounge", "Floor Lamp", |k| {
        matches!(k, CapabilityKind::Brightness)
    });
    let (_, floor_s) = find("Lounge", "Floor Lamp", |k| {
        matches!(k, CapabilityKind::Switch)
    });
    let (ceil, ceil_s) = find("Lounge", "Ceiling Lights", |k| {
        matches!(k, CapabilityKind::Switch)
    });
    let (fan, fan_c) = find("Bathroom", "Fan", |k| matches!(k, CapabilityKind::Fan));
    let (_, humidity) = find("Bathroom", "Humidity", |k| {
        matches!(k, CapabilityKind::Humidity)
    });
    let (front_door, front_door_lock) = find("Lounge", "Front Door", |kind| {
        matches!(kind, CapabilityKind::Lock)
    });
    let (_, doorbell_event) = find("Lounge", "Doorbell", |kind| {
        matches!(kind, CapabilityKind::ButtonEvent)
    });
    let (_, lounge_temperature) = find("Lounge", "Temperature", |kind| {
        matches!(kind, CapabilityKind::Temperature)
    });
    let (_, outside_temperature) = find("Outside", "Temperature", |kind| {
        matches!(kind, CapabilityKind::Temperature)
    });
    let (vacuum, vacuum_command) = find("Lounge", "Robot Cleaner", |kind| {
        matches!(kind, CapabilityKind::VacuumCommand)
    });
    let movie = Scene {
        id: Uuid::new_v4(),
        name: "Movie Night".into(),
        icon: "film".into(),
        actions: vec![
            SceneAction {
                device_id: ceil,
                capability_id: ceil_s,
                value: CapabilityValue::Boolean(false),
            },
            SceneAction {
                device_id: floor,
                capability_id: floor_b,
                value: CapabilityValue::Number(20.0),
            },
            SceneAction {
                device_id: floor,
                capability_id: floor_s,
                value: CapabilityValue::Boolean(true),
            },
        ],
    };
    let scenes = vec![
        Scene {
            id: Uuid::new_v4(),
            name: "Good Morning".into(),
            icon: "sun".into(),
            actions: vec![
                SceneAction {
                    device_id: ceil,
                    capability_id: ceil_s,
                    value: CapabilityValue::Boolean(true),
                },
                SceneAction {
                    device_id: floor,
                    capability_id: floor_b,
                    value: CapabilityValue::Number(70.0),
                },
                SceneAction {
                    device_id: floor,
                    capability_id: floor_s,
                    value: CapabilityValue::Boolean(true),
                },
            ],
        },
        movie,
        Scene {
            id: Uuid::new_v4(),
            name: "Away".into(),
            icon: "house".into(),
            actions: vec![
                SceneAction {
                    device_id: ceil,
                    capability_id: ceil_s,
                    value: CapabilityValue::Boolean(false),
                },
                SceneAction {
                    device_id: floor,
                    capability_id: floor_b,
                    value: CapabilityValue::Number(0.0),
                },
                SceneAction {
                    device_id: floor,
                    capability_id: floor_s,
                    value: CapabilityValue::Boolean(false),
                },
                SceneAction {
                    device_id: front_door,
                    capability_id: front_door_lock,
                    value: CapabilityValue::Boolean(true),
                },
            ],
        },
        Scene {
            id: Uuid::new_v4(),
            name: "Good Night".into(),
            icon: "moon".into(),
            actions: vec![
                SceneAction {
                    device_id: ceil,
                    capability_id: ceil_s,
                    value: CapabilityValue::Boolean(false),
                },
                SceneAction {
                    device_id: floor,
                    capability_id: floor_b,
                    value: CapabilityValue::Number(0.0),
                },
                SceneAction {
                    device_id: floor,
                    capability_id: floor_s,
                    value: CapabilityValue::Boolean(false),
                },
                SceneAction {
                    device_id: front_door,
                    capability_id: front_door_lock,
                    value: CapabilityValue::Boolean(true),
                },
            ],
        },
    ];
    let mut away_actions: Vec<AutomationAction> = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| device.name.contains("Light") || device.name.contains("Lamp"))
        .flat_map(|device| {
            device
                .capabilities
                .iter()
                .filter_map(move |capability| match capability.kind {
                    CapabilityKind::Switch => Some(AutomationAction::SetCapability {
                        device_id: device.id,
                        capability_id: capability.id,
                        value: CapabilityValue::Boolean(false),
                    }),
                    CapabilityKind::Brightness => Some(AutomationAction::SetCapability {
                        device_id: device.id,
                        capability_id: capability.id,
                        value: CapabilityValue::Number(0.0),
                    }),
                    _ => None,
                })
        })
        .collect();
    away_actions.push(AutomationAction::SetCapability {
        device_id: vacuum,
        capability_id: vacuum_command,
        value: CapabilityValue::Text("start".into()),
    });
    let automations = vec![
        Automation {
            id: Uuid::new_v4(),
            name: "Bathroom fan on high humidity".into(),
            enabled: true,
            trigger: AutomationTrigger::NumericAbove {
                capability_id: humidity,
                value: 70.0,
            },
            actions: vec![AutomationAction::SetCapability {
                device_id: fan,
                capability_id: fan_c,
                value: CapabilityValue::Boolean(true),
            }],
            conditions: vec![],
            cooldown_seconds: 300,
            policy: AutomationPolicy {
                for_seconds: 180,
                hysteresis: 3.0,
                ..AutomationPolicy::default()
            },
            last_run: None,
        },
        Automation {
            id: Uuid::new_v4(),
            name: "Bathroom fan after humidity clears".into(),
            enabled: true,
            trigger: AutomationTrigger::NumericBelow {
                capability_id: humidity,
                value: 60.0,
            },
            actions: vec![AutomationAction::SetCapability {
                device_id: fan,
                capability_id: fan_c,
                value: CapabilityValue::Boolean(false),
            }],
            conditions: vec![],
            cooldown_seconds: 300,
            policy: AutomationPolicy {
                for_seconds: 300,
                hysteresis: 3.0,
                ..AutomationPolicy::default()
            },
            last_run: None,
        },
        Automation {
            id: Uuid::new_v4(),
            name: "Doorbell announcement".into(),
            enabled: true,
            trigger: AutomationTrigger::EventReceived {
                capability_id: doorbell_event,
                value: Some("press".into()),
            },
            actions: vec![AutomationAction::CreateNotification {
                message: "Someone is at the front door.".into(),
            }],
            conditions: vec![],
            cooldown_seconds: 5,
            policy: AutomationPolicy::default(),
            last_run: None,
        },
        Automation {
            id: Uuid::new_v4(),
            name: "Hot lounge advice".into(),
            enabled: true,
            trigger: AutomationTrigger::NumericAbove {
                capability_id: lounge_temperature,
                value: 24.0,
            },
            conditions: vec![AutomationCondition::CapabilityComparison {
                left_capability_id: outside_temperature,
                operator: ComparisonOperator::LessThan,
                right_capability_id: lounge_temperature,
                margin: 2.0,
            }],
            actions: vec![AutomationAction::CreateNotification {
                message: "It's cooler outside. Consider opening the windows.".into(),
            }],
            cooldown_seconds: 1_800,
            policy: AutomationPolicy {
                for_seconds: 300,
                hysteresis: 0.5,
                ..AutomationPolicy::default()
            },
            last_run: None,
        },
        Automation {
            id: Uuid::new_v4(),
            name: "No one home".into(),
            enabled: true,
            trigger: AutomationTrigger::HouseholdModeChanged {
                mode: HouseholdMode::Away,
            },
            conditions: vec![],
            actions: away_actions,
            cooldown_seconds: 0,
            policy: AutomationPolicy::default(),
            last_run: None,
        },
    ];
    (home, scenes, automations)
}

fn simulated_energy_device(
    room_id: Uuid,
    name: &str,
    role: EnergyRole,
    power_w: f64,
    energy_kwh: Option<f64>,
    battery_percent: Option<f64>,
) -> Device {
    let mut capabilities = vec![cap(
        CapabilityKind::Power,
        "Live power",
        CapabilityValue::Number(power_w),
        Some("W"),
        false,
    )];
    if let Some(value) = energy_kwh {
        capabilities.push(cap(
            CapabilityKind::Energy,
            "Energy today",
            CapabilityValue::Number(value),
            Some("kWh"),
            false,
        ));
    }
    if let Some(value) = battery_percent {
        capabilities.push(cap(
            CapabilityKind::Battery,
            "Charge",
            CapabilityValue::Number(value),
            Some("%"),
            false,
        ));
        capabilities.push(cap(
            CapabilityKind::EnergyStorage,
            "Stored energy",
            CapabilityValue::Number(value * 0.135),
            Some("kWh"),
            false,
        ));
    }
    Device {
        id: Uuid::new_v4(),
        room_id,
        name: name.into(),
        available: true,
        capabilities,
        metadata: DeviceMetadata {
            protocol: Some("simulation".into()),
            integration: Some("simulation".into()),
            energy_role: Some(role),
            ..DeviceMetadata::default()
        },
    }
}

/// Adds the energy vertical slice to both new seed data and older persisted snapshots.
pub fn ensure_energy_devices(home: &mut Home) {
    for room in &mut home.rooms {
        for device in &mut room.devices {
            let is_load = device.capabilities.iter().any(|capability| {
                matches!(
                    capability.kind,
                    CapabilityKind::Switch | CapabilityKind::Brightness | CapabilityKind::Fan
                )
            });
            if is_load {
                device.metadata.energy_role = Some(EnergyRole::Load);
                if !device
                    .capabilities
                    .iter()
                    .any(|capability| capability.kind == CapabilityKind::Power)
                {
                    device.capabilities.push(cap(
                        CapabilityKind::Power,
                        "Power draw",
                        CapabilityValue::Number(0.3),
                        Some("W"),
                        false,
                    ));
                }
            }
            if device.name == "Energy Monitor" {
                device.metadata.energy_role = Some(EnergyRole::Grid);
            }
        }
    }

    for (room_name, device_name, watts, energy_kwh) in [
        ("Kitchen", "Refrigerator", 94.0, 0.84),
        ("Office", "Network Rack", 72.0, 0.63),
        ("Lounge", "Entertainment", 38.0, 0.32),
    ] {
        if let Some(room) = home.rooms.iter_mut().find(|room| room.name == room_name) {
            if let Some(device) = room
                .devices
                .iter_mut()
                .find(|device| device.name == device_name)
            {
                if let Some(capability) = device
                    .capabilities
                    .iter_mut()
                    .find(|capability| capability.kind == CapabilityKind::Energy)
                    && capability.value.number().is_some_and(|value| value < 0.1)
                {
                    capability.value = CapabilityValue::Number(energy_kwh);
                }
            } else {
                room.devices.push(simulated_energy_device(
                    room.id,
                    device_name,
                    EnergyRole::Load,
                    watts,
                    Some(energy_kwh),
                    None,
                ));
            }
        }
    }

    if let Some(room) = home.rooms.iter_mut().find(|room| room.name == "Outside")
        && !room
            .devices
            .iter()
            .any(|device| device.name == "Solar Array")
    {
        room.devices.push(simulated_energy_device(
            room.id,
            "Solar Array",
            EnergyRole::Solar,
            1_420.0,
            Some(6.4),
            None,
        ));
    }
    if let Some(room) = home.rooms.iter_mut().find(|room| room.name == "Lounge")
        && !room
            .devices
            .iter()
            .any(|device| device.name == "Home Battery")
    {
        room.devices.push(simulated_energy_device(
            room.id,
            "Home Battery",
            EnergyRole::Battery,
            410.0,
            None,
            Some(68.0),
        ));
    }
}

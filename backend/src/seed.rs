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
        constraints: None,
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

pub fn virtual_device_templates() -> Vec<VirtualDeviceTemplateInfo> {
    use VirtualDeviceTemplate::*;
    [
        (Light, "Light", "Dimmable light with live power use"),
        (
            ClimateSensor,
            "Climate sensor",
            "Smooth temperature and humidity readings",
        ),
        (
            PresenceSensor,
            "Presence sensor",
            "Controllable occupancy and motion for testing rules",
        ),
        (
            SmartPlug,
            "Smart plug",
            "Switchable outlet with power and energy",
        ),
        (Fan, "Fan", "On/off and variable-speed fan"),
        (Lock, "Door lock", "Lock state and battery level"),
        (
            ContactSensor,
            "Contact sensor",
            "Open/closed state and battery level",
        ),
        (Camera, "Camera", "Local test preview and motion events"),
        (
            RobotVacuum,
            "Robot vacuum",
            "Cleaning, room selection and dock controls",
        ),
        (RobotMower, "Robot mower", "Mowing, pause and dock controls"),
        (
            EnergyMeter,
            "Energy meter",
            "Live whole-home power and accumulated energy",
        ),
        (
            InputBoolean,
            "Toggle helper",
            "A persisted boolean for automations",
        ),
        (
            InputNumber,
            "Number helper",
            "A constrained persisted number",
        ),
        (
            InputDatetime,
            "Date & time helper",
            "A persisted date, time, or both",
        ),
        (
            InputSelect,
            "Choice helper",
            "A persisted choice from configured options",
        ),
        (InputText, "Text helper", "A validated persisted text value"),
        (
            InputButton,
            "Button helper",
            "A stateless automation trigger",
        ),
        (Counter, "Counter", "A bounded persisted counter"),
        (
            Threshold,
            "Threshold",
            "A binary value derived from a numeric source",
        ),
        (
            MinMax,
            "Min/max",
            "Minimum, maximum, mean, median, sum or range across sources",
        ),
        (
            Derivative,
            "Derivative",
            "Rate of change for a numeric source",
        ),
        (
            Integral,
            "Integral",
            "Trapezoidal accumulation for a numeric source",
        ),
        (
            Statistics,
            "Statistics",
            "Rolling statistics over a numeric source",
        ),
        (
            Filter,
            "Filter",
            "A rolling mean that smooths a numeric source",
        ),
        (Trend, "Trend", "A binary rising or falling trend detector"),
        (
            Group,
            "Group",
            "Any/all aggregation across boolean capabilities",
        ),
        (
            MoldIndicator,
            "Mold indicator",
            "Local mold-risk calculation from climate sources",
        ),
        (
            Compensation,
            "Compensation",
            "Polynomial correction for a numeric source",
        ),
        (
            Bayesian,
            "Bayesian sensor",
            "Weighted probability across observations",
        ),
        (
            Proximity,
            "Proximity",
            "Nearest absolute distance across numeric sources",
        ),
        (
            UtilityMeter,
            "Utility meter",
            "Positive consumption accumulated from a total",
        ),
        (
            HistoryStats,
            "History stats",
            "Time, count or ratio from persisted state history",
        ),
        (
            Template,
            "Template",
            "Safe structured aggregation without user code",
        ),
        (
            TimesOfDay,
            "Times of day",
            "A timezone-aware active time range",
        ),
        (
            Workday,
            "Workday",
            "Configured weekdays with date exclusions",
        ),
        (Holiday, "Holiday", "Configured local calendar dates"),
        (Random, "Random", "A bounded value refreshed each minute"),
        (
            GenericThermostat,
            "Generic thermostat",
            "Hysteresis control for a heating capability",
        ),
        (
            GenericHygrostat,
            "Generic hygrostat",
            "Hysteresis control for a humidity capability",
        ),
        (
            Timer,
            "Timer",
            "A persisted start, pause and cancel countdown",
        ),
        (
            Alert,
            "Alert",
            "A source-backed internal notification alert",
        ),
    ]
    .into_iter()
    .map(|(id, name, description)| VirtualDeviceTemplateInfo {
        id,
        name: name.into(),
        description: description.into(),
    })
    .collect()
}

pub fn virtual_device(
    template: VirtualDeviceTemplate,
    room_id: Uuid,
    room_names: Vec<String>,
    custom_name: Option<String>,
    helper: HelperOptions,
) -> Device {
    use VirtualDeviceTemplate::*;
    let default_name = virtual_device_templates()
        .into_iter()
        .find(|item| item.id == template)
        .map(|item| item.name)
        .unwrap_or_else(|| "Virtual device".into());
    let mut device = match template {
        Light => light(room_id, &default_name),
        ClimateSensor => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
            available: true,
            capabilities: vec![
                cap(
                    CapabilityKind::Temperature,
                    "Temperature",
                    CapabilityValue::Number(22.0),
                    Some("°C"),
                    false,
                ),
                cap(
                    CapabilityKind::Humidity,
                    "Humidity",
                    CapabilityValue::Number(47.0),
                    Some("%"),
                    false,
                ),
                cap(
                    CapabilityKind::Battery,
                    "Battery",
                    CapabilityValue::Number(92.0),
                    Some("%"),
                    false,
                ),
            ],
            metadata: DeviceMetadata::default(),
        },
        PresenceSensor => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
            available: true,
            capabilities: vec![
                cap(
                    CapabilityKind::Occupancy,
                    "Occupancy",
                    CapabilityValue::Boolean(false),
                    None,
                    true,
                ),
                cap(
                    CapabilityKind::Motion,
                    "Motion",
                    CapabilityValue::Boolean(false),
                    None,
                    true,
                ),
            ],
            metadata: DeviceMetadata::default(),
        },
        SmartPlug => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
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
                    CapabilityKind::Power,
                    "Power draw",
                    CapabilityValue::Number(0.3),
                    Some("W"),
                    false,
                ),
                cap(
                    CapabilityKind::Energy,
                    "Energy today",
                    CapabilityValue::Number(0.0),
                    Some("kWh"),
                    false,
                ),
            ],
            metadata: DeviceMetadata {
                energy_role: Some(EnergyRole::Load),
                ..DeviceMetadata::default()
            },
        },
        Fan => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
            available: true,
            capabilities: vec![
                cap(
                    CapabilityKind::Fan,
                    "Power",
                    CapabilityValue::Boolean(false),
                    None,
                    true,
                ),
                cap(
                    CapabilityKind::FanPercentage,
                    "Speed",
                    CapabilityValue::Number(50.0),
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
        },
        Lock => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
            available: true,
            capabilities: vec![
                cap(
                    CapabilityKind::Lock,
                    "Locked",
                    CapabilityValue::Boolean(true),
                    None,
                    true,
                ),
                cap(
                    CapabilityKind::Battery,
                    "Battery",
                    CapabilityValue::Number(88.0),
                    Some("%"),
                    false,
                ),
            ],
            metadata: DeviceMetadata::default(),
        },
        ContactSensor => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
            available: true,
            capabilities: vec![
                cap(
                    CapabilityKind::Contact,
                    "Open",
                    CapabilityValue::Boolean(false),
                    None,
                    true,
                ),
                cap(
                    CapabilityKind::Battery,
                    "Battery",
                    CapabilityValue::Number(96.0),
                    Some("%"),
                    false,
                ),
            ],
            metadata: DeviceMetadata::default(),
        },
        Camera => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
            available: true,
            capabilities: vec![
                cap(
                    CapabilityKind::CameraStream,
                    "Live stream",
                    CapabilityValue::Boolean(true),
                    None,
                    false,
                ),
                selectable_cap(
                    CapabilityKind::Enumeration,
                    "Recording mode",
                    CapabilityValue::Text("detections".into()),
                    &["never", "detections", "always"],
                ),
                cap(
                    CapabilityKind::Motion,
                    "Motion",
                    CapabilityValue::Boolean(false),
                    None,
                    true,
                ),
            ],
            metadata: DeviceMetadata::default(),
        },
        RobotVacuum => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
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
                    options: room_names.clone(),
                    ..cap(
                        CapabilityKind::VacuumAreas,
                        "Clean rooms",
                        CapabilityValue::TextList(vec![
                            room_names.first().cloned().unwrap_or_else(|| "Home".into()),
                        ]),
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
            metadata: DeviceMetadata::default(),
        },
        RobotMower => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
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
                    CapabilityValue::Text("start".into()),
                    &["start", "pause", "return_home"],
                ),
                cap(
                    CapabilityKind::Battery,
                    "Charge",
                    CapabilityValue::Number(91.0),
                    Some("%"),
                    false,
                ),
            ],
            metadata: DeviceMetadata::default(),
        },
        EnergyMeter => Device {
            id: Uuid::new_v4(),
            room_id,
            name: default_name,
            available: true,
            capabilities: vec![
                cap(
                    CapabilityKind::Power,
                    "Live power",
                    CapabilityValue::Number(420.0),
                    Some("W"),
                    false,
                ),
                cap(
                    CapabilityKind::Energy,
                    "Energy today",
                    CapabilityValue::Number(2.1),
                    Some("kWh"),
                    false,
                ),
            ],
            metadata: DeviceMetadata {
                energy_role: Some(EnergyRole::Grid),
                ..DeviceMetadata::default()
            },
        },
        InputBoolean => helper_device(
            room_id,
            (&default_name, "input_boolean"),
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(helper.initial_boolean.unwrap_or(false)),
            None,
            vec![],
            None,
        ),
        InputNumber => {
            let minimum = helper.minimum.unwrap_or(0.0);
            let maximum = helper.maximum.unwrap_or(100.0);
            let step = helper.step.unwrap_or(1.0);
            helper_device(
                room_id,
                (&default_name, "input_number"),
                CapabilityKind::Count,
                CapabilityValue::Number(helper.initial_number.unwrap_or(minimum)),
                helper.unit,
                vec![],
                Some(CapabilityConstraints {
                    minimum: Some(minimum),
                    maximum: Some(maximum),
                    step: Some(step),
                    ..empty_constraints()
                }),
            )
        }
        InputDatetime => {
            let has_date = helper.has_date.unwrap_or(true);
            let has_time = helper.has_time.unwrap_or(true);
            let initial = helper
                .initial_text
                .unwrap_or_else(|| match (has_date, has_time) {
                    (true, true) => chrono::Utc::now().format("%Y-%m-%dT%H:%M").to_string(),
                    (true, false) => chrono::Utc::now().format("%Y-%m-%d").to_string(),
                    _ => chrono::Utc::now().format("%H:%M").to_string(),
                });
            helper_device(
                room_id,
                (&default_name, "input_datetime"),
                CapabilityKind::Timestamp,
                CapabilityValue::Text(initial),
                None,
                vec![],
                Some(CapabilityConstraints {
                    has_date,
                    has_time,
                    ..empty_constraints()
                }),
            )
        }
        InputSelect => {
            let options = helper
                .options
                .unwrap_or_else(|| vec!["Home".into(), "Away".into()]);
            let initial = helper
                .initial_text
                .filter(|initial| options.contains(initial))
                .unwrap_or_else(|| options[0].clone());
            helper_device(
                room_id,
                (&default_name, "input_select"),
                CapabilityKind::Enumeration,
                CapabilityValue::Text(initial),
                None,
                options,
                None,
            )
        }
        InputText => helper_device(
            room_id,
            (&default_name, "input_text"),
            CapabilityKind::Text,
            CapabilityValue::Text(helper.initial_text.unwrap_or_default()),
            None,
            vec![],
            Some(CapabilityConstraints {
                minimum_length: Some(helper.minimum_length.unwrap_or(0)),
                maximum_length: Some(helper.maximum_length.unwrap_or(100)),
                pattern: helper.pattern,
                password: helper.password.unwrap_or(false),
                ..empty_constraints()
            }),
        ),
        InputButton => helper_device(
            room_id,
            (&default_name, "input_button"),
            CapabilityKind::ButtonEvent,
            CapabilityValue::Text("press".into()),
            None,
            vec!["press".into()],
            None,
        ),
        Counter => {
            let minimum = helper.minimum.unwrap_or(0.0);
            let maximum = helper.maximum.unwrap_or(f64::MAX);
            helper_device(
                room_id,
                (&default_name, "counter"),
                CapabilityKind::Count,
                CapabilityValue::Number(helper.initial_number.unwrap_or(minimum)),
                None,
                vec![],
                Some(CapabilityConstraints {
                    minimum: Some(minimum),
                    maximum: Some(maximum),
                    step: Some(helper.step.unwrap_or(1.0)),
                    ..empty_constraints()
                }),
            )
        }
        Threshold => derived_helper_device(
            room_id,
            &default_name,
            "threshold",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::Threshold,
        ),
        MinMax => derived_helper_device(
            room_id,
            &default_name,
            "min_max",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::MinMax,
        ),
        Derivative => derived_helper_device(
            room_id,
            &default_name,
            "derivative",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Derivative,
        ),
        Integral => derived_helper_device(
            room_id,
            &default_name,
            "integration",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Integral,
        ),
        Statistics => derived_helper_device(
            room_id,
            &default_name,
            "statistics",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Statistics,
        ),
        Filter => derived_helper_device(
            room_id,
            &default_name,
            "filter",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Filter,
        ),
        Trend => derived_helper_device(
            room_id,
            &default_name,
            "trend",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::Trend,
        ),
        Group => derived_helper_device(
            room_id,
            &default_name,
            "group",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::Group,
        ),
        MoldIndicator => derived_helper_device(
            room_id,
            &default_name,
            "mold_indicator",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            HelperOptions {
                unit: Some("%".into()),
                ..helper
            },
            HelperKind::MoldIndicator,
        ),
        Compensation => derived_helper_device(
            room_id,
            &default_name,
            "compensation",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Compensation,
        ),
        Bayesian => derived_helper_device(
            room_id,
            &default_name,
            "bayesian",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::Bayesian,
        ),
        Proximity => derived_helper_device(
            room_id,
            &default_name,
            "proximity",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Proximity,
        ),
        UtilityMeter => derived_helper_device(
            room_id,
            &default_name,
            "utility_meter",
            CapabilityKind::Energy,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::UtilityMeter,
        ),
        HistoryStats => derived_helper_device(
            room_id,
            &default_name,
            "history_stats",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::HistoryStats,
        ),
        Template => derived_helper_device(
            room_id,
            &default_name,
            "template",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Template,
        ),
        TimesOfDay => derived_helper_device(
            room_id,
            &default_name,
            "tod",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::TimesOfDay,
        ),
        Workday => derived_helper_device(
            room_id,
            &default_name,
            "workday",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::Workday,
        ),
        Holiday => derived_helper_device(
            room_id,
            &default_name,
            "holiday",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::Holiday,
        ),
        Random => derived_helper_device(
            room_id,
            &default_name,
            "random",
            CapabilityKind::Count,
            CapabilityValue::Number(0.0),
            helper,
            HelperKind::Random,
        ),
        GenericThermostat => controller_helper_device(
            room_id,
            &default_name,
            ("generic_thermostat", HelperKind::GenericThermostat),
            helper,
            (21.0, "°C", CapabilityKind::TargetTemperature),
        ),
        GenericHygrostat => controller_helper_device(
            room_id,
            &default_name,
            ("generic_hygrostat", HelperKind::GenericHygrostat),
            helper,
            (55.0, "%", CapabilityKind::TargetHumidity),
        ),
        Timer => timer_helper_device(room_id, &default_name, helper),
        Alert => derived_helper_device(
            room_id,
            &default_name,
            "alert",
            CapabilityKind::GenericBoolean,
            CapabilityValue::Boolean(false),
            helper,
            HelperKind::Alert,
        ),
    };
    if let Some(name) = custom_name.filter(|name| !name.trim().is_empty()) {
        device.name = name.trim().chars().take(80).collect();
    }
    let helper_protocol = match template {
        InputBoolean => Some("input_boolean"),
        InputNumber => Some("input_number"),
        InputDatetime => Some("input_datetime"),
        InputSelect => Some("input_select"),
        InputText => Some("input_text"),
        InputButton => Some("input_button"),
        Counter => Some("counter"),
        Threshold => Some("threshold"),
        MinMax => Some("min_max"),
        Derivative => Some("derivative"),
        Integral => Some("integration"),
        Statistics => Some("statistics"),
        Filter => Some("filter"),
        Trend => Some("trend"),
        Group => Some("group"),
        MoldIndicator => Some("mold_indicator"),
        Compensation => Some("compensation"),
        Bayesian => Some("bayesian"),
        Proximity => Some("proximity"),
        UtilityMeter => Some("utility_meter"),
        HistoryStats => Some("history_stats"),
        Template => Some("template"),
        TimesOfDay => Some("tod"),
        Workday => Some("workday"),
        Holiday => Some("holiday"),
        Random => Some("random"),
        GenericThermostat => Some("generic_thermostat"),
        GenericHygrostat => Some("generic_hygrostat"),
        Timer => Some("timer"),
        Alert => Some("alert"),
        _ => None,
    };
    device.metadata.protocol = Some(helper_protocol.unwrap_or("virtual").into());
    device.metadata.integration = Some(
        if helper_protocol.is_some() {
            "helper"
        } else {
            "virtual"
        }
        .into(),
    );
    device.metadata.manufacturer = Some("Haven".into());
    device.metadata.model = Some(format!("Virtual {:?}", template));
    device.metadata.last_seen = Some(chrono::Utc::now());
    device
}

fn empty_constraints() -> CapabilityConstraints {
    CapabilityConstraints {
        minimum: None,
        maximum: None,
        step: None,
        minimum_length: None,
        maximum_length: None,
        pattern: None,
        password: false,
        has_date: false,
        has_time: false,
    }
}

fn helper_device(
    room_id: Uuid,
    identity: (&str, &str),
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<String>,
    options: Vec<String>,
    constraints: Option<CapabilityConstraints>,
) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id,
        name: identity.0.into(),
        available: true,
        capabilities: vec![Capability {
            id: Uuid::new_v4(),
            kind,
            name: "Value".into(),
            writable: true,
            unit,
            value,
            state_class: None,
            options,
            constraints,
        }],
        metadata: DeviceMetadata {
            protocol: Some(identity.1.into()),
            integration: Some("helper".into()),
            ..DeviceMetadata::default()
        },
    }
}

fn derived_helper_device(
    room_id: Uuid,
    name: &str,
    protocol: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    helper: HelperOptions,
    helper_kind: HelperKind,
) -> Device {
    let unit = helper.unit.clone();
    Device {
        id: Uuid::new_v4(),
        room_id,
        name: name.into(),
        available: true,
        capabilities: vec![Capability {
            id: Uuid::new_v4(),
            kind,
            name: "Value".into(),
            writable: false,
            unit,
            value,
            state_class: None,
            options: vec![],
            constraints: None,
        }],
        metadata: DeviceMetadata {
            protocol: Some(protocol.into()),
            integration: Some("helper".into()),
            helper: Some(HelperDefinition {
                kind: helper_kind,
                source_capability_ids: helper.source_capability_ids.unwrap_or_default(),
                mode: helper.mode,
                lower: helper.lower,
                upper: helper.upper,
                window: helper.window.unwrap_or(20),
                coefficients: helper.coefficients.unwrap_or_default(),
                options: helper.options.unwrap_or_default(),
                timezone: helper.timezone,
                output_capability_id: None,
                actuator_capability_id: helper.actuator_capability_id,
            }),
            ..DeviceMetadata::default()
        },
    }
}

fn controller_helper_device(
    room_id: Uuid,
    name: &str,
    identity: (&str, HelperKind),
    helper: HelperOptions,
    target: (f64, &str, CapabilityKind),
) -> Device {
    let target_id = Uuid::new_v4();
    let active_id = Uuid::new_v4();
    let measurement_id = helper
        .source_capability_ids
        .as_ref()
        .and_then(|ids| ids.first())
        .copied()
        .unwrap_or_else(Uuid::nil);
    let target_value = helper.initial_number.unwrap_or(target.0);
    Device {
        id: Uuid::new_v4(),
        room_id,
        name: name.into(),
        available: true,
        capabilities: vec![
            Capability {
                id: target_id,
                kind: target.2,
                name: "Target".into(),
                writable: true,
                unit: Some(target.1.into()),
                value: CapabilityValue::Number(target_value),
                state_class: None,
                options: vec![],
                constraints: Some(CapabilityConstraints {
                    minimum: helper.minimum,
                    maximum: helper.maximum,
                    step: Some(helper.step.unwrap_or(0.5)),
                    ..empty_constraints()
                }),
            },
            Capability {
                id: active_id,
                kind: CapabilityKind::Running,
                name: "Calling for service".into(),
                writable: false,
                unit: None,
                value: CapabilityValue::Boolean(false),
                state_class: None,
                options: vec![],
                constraints: None,
            },
        ],
        metadata: DeviceMetadata {
            protocol: Some(identity.0.into()),
            integration: Some("helper".into()),
            helper: Some(HelperDefinition {
                kind: identity.1,
                source_capability_ids: vec![measurement_id, target_id],
                mode: helper.mode,
                lower: helper.lower,
                upper: helper.upper,
                window: 2,
                coefficients: vec![],
                options: vec![],
                timezone: None,
                output_capability_id: Some(active_id),
                actuator_capability_id: helper.actuator_capability_id,
            }),
            ..DeviceMetadata::default()
        },
    }
}

fn timer_helper_device(room_id: Uuid, name: &str, helper: HelperOptions) -> Device {
    let duration = helper.initial_number.unwrap_or(300.0).round().max(1.0);
    let state_id = Uuid::new_v4();
    let remaining_id = Uuid::new_v4();
    Device {
        id: Uuid::new_v4(),
        room_id,
        name: name.into(),
        available: true,
        capabilities: vec![
            Capability {
                id: state_id,
                kind: CapabilityKind::Enumeration,
                name: "State".into(),
                writable: true,
                unit: None,
                value: CapabilityValue::Text("idle".into()),
                state_class: None,
                options: vec!["idle".into(), "active".into(), "paused".into()],
                constraints: None,
            },
            Capability {
                id: remaining_id,
                kind: CapabilityKind::Duration,
                name: "Remaining".into(),
                writable: false,
                unit: Some("s".into()),
                value: CapabilityValue::Number(duration),
                state_class: None,
                options: vec![],
                constraints: None,
            },
        ],
        metadata: DeviceMetadata {
            protocol: Some("timer".into()),
            integration: Some("helper".into()),
            helper: Some(HelperDefinition {
                kind: HelperKind::Timer,
                source_capability_ids: vec![state_id],
                mode: None,
                lower: Some(duration),
                upper: None,
                window: 2,
                coefficients: vec![],
                options: vec![],
                timezone: None,
                output_capability_id: Some(remaining_id),
                actuator_capability_id: None,
            }),
            ..DeviceMetadata::default()
        },
    }
}

pub fn valid_helper_options(template: VirtualDeviceTemplate, helper: &HelperOptions) -> bool {
    use VirtualDeviceTemplate::*;
    match template {
        InputNumber | Counter => {
            let minimum = helper.minimum.unwrap_or(0.0);
            let maximum =
                helper
                    .maximum
                    .unwrap_or(if template == Counter { f64::MAX } else { 100.0 });
            let step = helper.step.unwrap_or(1.0);
            minimum.is_finite()
                && maximum.is_finite()
                && minimum < maximum
                && step.is_finite()
                && step > 0.0
                && helper
                    .initial_number
                    .is_none_or(|value| value.is_finite() && value >= minimum && value <= maximum)
                && helper.unit.as_ref().is_none_or(|unit| unit.len() <= 24)
        }
        InputDatetime => {
            let constraints = CapabilityConstraints {
                has_date: helper.has_date.unwrap_or(true),
                has_time: helper.has_time.unwrap_or(true),
                ..empty_constraints()
            };
            (constraints.has_date || constraints.has_time)
                && helper
                    .initial_text
                    .as_ref()
                    .is_none_or(|value| crate::domain::valid_datetime_helper(value, &constraints))
        }
        InputSelect => {
            let options = helper.options.as_ref();
            options.is_none_or(|options| {
                !options.is_empty()
                    && options.len() <= 100
                    && options
                        .iter()
                        .all(|option| !option.is_empty() && option.len() <= 100)
                    && options
                        .iter()
                        .enumerate()
                        .all(|(index, option)| !options[..index].contains(option))
                    && helper
                        .initial_text
                        .as_ref()
                        .is_none_or(|initial| options.contains(initial))
            })
        }
        InputText => {
            let minimum = helper.minimum_length.unwrap_or(0);
            let maximum = helper.maximum_length.unwrap_or(100);
            minimum <= maximum
                && maximum <= 1024
                && helper.pattern.as_ref().is_none_or(|pattern| {
                    pattern.len() <= 256 && regex::Regex::new(pattern).is_ok()
                })
                && helper.initial_text.as_ref().is_none_or(|value| {
                    let length = value.chars().count();
                    length >= minimum && length <= maximum
                })
        }
        TimesOfDay => {
            let options = helper.options.as_deref().unwrap_or(&[]);
            options.len() == 2
                && options
                    .iter()
                    .all(|value| chrono::NaiveTime::parse_from_str(value, "%H:%M").is_ok())
                && helper
                    .timezone
                    .as_deref()
                    .unwrap_or("UTC")
                    .parse::<chrono_tz::Tz>()
                    .is_ok()
        }
        Workday => {
            helper
                .timezone
                .as_deref()
                .unwrap_or("UTC")
                .parse::<chrono_tz::Tz>()
                .is_ok()
                && helper.options.as_ref().is_none_or(|values| {
                    values.len() <= 64
                        && values.iter().all(|value| {
                            matches!(
                                value.to_ascii_lowercase().as_str(),
                                "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun"
                            ) || value.strip_prefix('!').is_some_and(|date| {
                                chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
                            })
                        })
                })
        }
        Holiday => {
            helper
                .timezone
                .as_deref()
                .unwrap_or("UTC")
                .parse::<chrono_tz::Tz>()
                .is_ok()
                && helper.options.as_ref().is_some_and(|values| {
                    !values.is_empty()
                        && values.len() <= 366
                        && values
                            .iter()
                            .all(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok())
                })
        }
        Random => {
            let minimum = helper.lower.unwrap_or(0.0);
            let maximum = helper.upper.unwrap_or(100.0);
            minimum.is_finite() && maximum.is_finite() && minimum < maximum
        }
        GenericThermostat | GenericHygrostat => {
            helper
                .source_capability_ids
                .as_ref()
                .is_some_and(|ids| ids.len() == 1)
                && helper.actuator_capability_id.is_some()
                && helper.initial_number.is_none_or(f64::is_finite)
                && helper.lower.unwrap_or(0.3).is_finite()
                && helper.lower.unwrap_or(0.3) >= 0.0
                && helper.upper.unwrap_or(0.3).is_finite()
                && helper.upper.unwrap_or(0.3) >= 0.0
        }
        Timer => {
            helper.initial_number.unwrap_or(300.0).is_finite()
                && (1.0..=31_536_000.0).contains(&helper.initial_number.unwrap_or(300.0))
        }
        Alert => helper
            .source_capability_ids
            .as_ref()
            .is_some_and(|ids| ids.len() == 1),
        Threshold | MinMax | Derivative | Integral | Statistics | Filter | Trend | Group
        | MoldIndicator | Compensation | Bayesian | Proximity | UtilityMeter | HistoryStats
        | Template => {
            let sources = helper.source_capability_ids.as_deref().unwrap_or_default();
            !sources.is_empty()
                && sources.len() <= 32
                && sources
                    .iter()
                    .enumerate()
                    .all(|(index, id)| !sources[..index].contains(id))
                && helper.window.unwrap_or(20) >= 2
                && helper.window.unwrap_or(20) <= 10_000
                && helper.lower.is_none_or(f64::is_finite)
                && helper.upper.is_none_or(f64::is_finite)
                && helper.unit.as_ref().is_none_or(|unit| unit.len() <= 24)
                && valid_calculation_mode(template, helper.mode.as_deref())
                && helper.coefficients.as_ref().is_none_or(|values| {
                    values.len() <= 32 && values.iter().all(|value| value.is_finite())
                })
                && match template {
                    MoldIndicator => sources.len() == 3,
                    Compensation | UtilityMeter | HistoryStats => sources.len() == 1,
                    Bayesian => helper
                        .coefficients
                        .as_ref()
                        .is_none_or(|weights| weights.len() == sources.len()),
                    _ => true,
                }
        }
        InputBoolean | InputButton => true,
        _ => helper_is_empty(helper),
    }
}

fn valid_calculation_mode(template: VirtualDeviceTemplate, mode: Option<&str>) -> bool {
    use VirtualDeviceTemplate::*;
    let allowed: &[&str] = match template {
        MinMax => &["min", "max", "mean", "median", "sum", "range"],
        Integral => &["seconds", "minutes", "hours", "days"],
        Statistics => &[
            "min",
            "max",
            "mean",
            "median",
            "sum",
            "range",
            "change",
            "count",
            "standard_deviation",
        ],
        Group => &["any", "all"],
        HistoryStats => &["time", "count", "ratio"],
        Template => &["min", "max", "mean", "median", "sum", "range", "any", "all"],
        _ => &[],
    };
    mode.is_none_or(|value| allowed.contains(&value))
}

fn helper_is_empty(helper: &HelperOptions) -> bool {
    serde_json::to_value(helper)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .is_some_and(|fields| fields.values().all(serde_json::Value::is_null))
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
                    protocol: Some("virtual".into()),
                    integration: Some("virtual".into()),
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
                    protocol: Some("virtual".into()),
                    integration: Some("virtual".into()),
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

/// First-run structure contains rooms but never silently installs test hardware.
pub fn initial() -> (Home, Vec<Scene>, Vec<Automation>) {
    let (mut home, _, _) = seed();
    for room in &mut home.rooms {
        room.devices.clear();
    }
    (home, Vec::new(), Vec::new())
}

#[cfg(test)]
fn virtual_energy_device(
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
            protocol: Some("virtual".into()),
            integration: Some("virtual".into()),
            energy_role: Some(role),
            ..DeviceMetadata::default()
        },
    }
}

/// Adds the energy vertical slice to both new seed data and older persisted snapshots.
#[cfg(test)]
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
                room.devices.push(virtual_energy_device(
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
        room.devices.push(virtual_energy_device(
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
        room.devices.push(virtual_energy_device(
            room.id,
            "Home Battery",
            EnergyRole::Battery,
            410.0,
            None,
            Some(68.0),
        ));
    }
}

#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn every_input_helper_is_persistable_and_automation_ready() {
        let room = Uuid::new_v4();
        for template in [
            VirtualDeviceTemplate::InputBoolean,
            VirtualDeviceTemplate::InputNumber,
            VirtualDeviceTemplate::InputDatetime,
            VirtualDeviceTemplate::InputSelect,
            VirtualDeviceTemplate::InputText,
            VirtualDeviceTemplate::InputButton,
            VirtualDeviceTemplate::Counter,
        ] {
            let device = virtual_device(
                template,
                room,
                vec!["Lounge".into()],
                None,
                HelperOptions::default(),
            );
            assert_eq!(device.metadata.integration.as_deref(), Some("helper"));
            assert_eq!(device.capabilities.len(), 1);
            assert!(device.capabilities[0].writable);
            serde_json::to_value(device).expect("helper serializes for persistence");
        }
    }

    #[test]
    fn every_calculated_helper_has_a_persisted_typed_definition() {
        let room = Uuid::new_v4();
        let source = Uuid::new_v4();
        for template in [
            VirtualDeviceTemplate::Threshold,
            VirtualDeviceTemplate::MinMax,
            VirtualDeviceTemplate::Derivative,
            VirtualDeviceTemplate::Integral,
            VirtualDeviceTemplate::Statistics,
            VirtualDeviceTemplate::Filter,
            VirtualDeviceTemplate::Trend,
            VirtualDeviceTemplate::Group,
            VirtualDeviceTemplate::MoldIndicator,
            VirtualDeviceTemplate::Compensation,
            VirtualDeviceTemplate::Bayesian,
            VirtualDeviceTemplate::Proximity,
            VirtualDeviceTemplate::UtilityMeter,
            VirtualDeviceTemplate::HistoryStats,
            VirtualDeviceTemplate::Template,
        ] {
            let options = HelperOptions {
                source_capability_ids: Some(if template == VirtualDeviceTemplate::MoldIndicator {
                    vec![source, Uuid::new_v4(), Uuid::new_v4()]
                } else {
                    vec![source]
                }),
                mode: match template {
                    VirtualDeviceTemplate::MinMax | VirtualDeviceTemplate::Statistics => {
                        Some("mean".into())
                    }
                    VirtualDeviceTemplate::Integral => Some("hours".into()),
                    VirtualDeviceTemplate::Group => Some("any".into()),
                    VirtualDeviceTemplate::HistoryStats => Some("ratio".into()),
                    VirtualDeviceTemplate::Template => Some("mean".into()),
                    _ => None,
                },
                ..HelperOptions::default()
            };
            assert!(valid_helper_options(template, &options));
            let device = virtual_device(template, room, vec!["Lounge".into()], None, options);
            assert!(!device.capabilities[0].writable);
            assert!(
                device.metadata.helper.as_ref().is_some_and(|helper| {
                    helper.source_capability_ids.first() == Some(&source)
                })
            );
            serde_json::to_value(device).expect("calculated helper serializes for persistence");
        }
    }

    #[test]
    fn helper_validation_rejects_unsafe_constraints() {
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputNumber,
            &HelperOptions {
                minimum: Some(10.0),
                maximum: Some(1.0),
                ..HelperOptions::default()
            }
        ));
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputSelect,
            &HelperOptions {
                options: Some(vec!["same".into(), "same".into()]),
                ..HelperOptions::default()
            }
        ));
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputText,
            &HelperOptions {
                pattern: Some("[".into()),
                ..HelperOptions::default()
            }
        ));
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputDatetime,
            &HelperOptions {
                has_date: Some(false),
                has_time: Some(false),
                ..HelperOptions::default()
            }
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_away_routine_is_not_suppressed_by_a_cooldown() {
        let automation = super::seed()
            .2
            .into_iter()
            .find(|automation| automation.name == "No one home")
            .expect("seeded away automation");
        assert_eq!(automation.cooldown_seconds, 0);
        assert!(!automation.actions.is_empty());
    }

    #[test]
    fn away_routine_starts_the_robot_cleaner() {
        let (home, _, automations) = super::seed();
        let cleaner = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.name == "Robot Cleaner")
            .expect("seeded robot cleaner");
        let command = cleaner
            .capabilities
            .iter()
            .find(|capability| capability.kind == CapabilityKind::VacuumCommand)
            .expect("vacuum command capability");
        let away = automations
            .iter()
            .find(|automation| automation.name == "No one home")
            .expect("away automation");

        assert!(away.actions.iter().any(|action| matches!(
            action,
            AutomationAction::SetCapability { device_id, capability_id, value }
                if *device_id == cleaner.id
                    && *capability_id == command.id
                    && value == &CapabilityValue::Text("start".into())
        )));
    }
}

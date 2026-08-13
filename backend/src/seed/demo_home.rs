use uuid::Uuid;

use crate::domain::{
    Area, Capability, CapabilityKind, CapabilityValue, Device, DeviceMetadata, EnergyRole, Home,
    Room,
};

use super::{cap, light, position_device, presence, selectable_cap, sensor};

const ROOM_CLIMATE: &[(&str, f64, f64)] = &[
    ("Lounge", 22.1, 46.0),
    ("Kitchen", 21.3, 50.0),
    ("Bedroom", 20.8, 43.0),
    ("Office", 22.4, 40.0),
    ("Bathroom", 23.1, 55.0),
    ("Outside", 14.8, 64.0),
];

pub(super) fn build() -> Home {
    let apartment_area_id = Uuid::new_v4();
    let exterior_area_id = Uuid::new_v4();
    let rooms = ROOM_CLIMATE
        .iter()
        .map(|&(name, temperature, humidity)| {
            build_room(
                name,
                temperature,
                humidity,
                apartment_area_id,
                exterior_area_id,
            )
        })
        .collect();
    Home {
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
        services: Vec::new(),
        rooms,
    }
}

fn build_room(
    name: &str,
    temperature: f64,
    humidity: f64,
    apartment_area_id: Uuid,
    exterior_area_id: Uuid,
) -> Room {
    let id = Uuid::new_v4();
    let mut devices = vec![
        sensor(
            id,
            "Temperature",
            CapabilityKind::Temperature,
            temperature,
            "°C",
        ),
        sensor(id, "Humidity", CapabilityKind::Humidity, humidity, "%"),
    ];
    if name != "Outside" {
        devices.extend(indoor_basics(id, name));
    }
    match name {
        "Lounge" => devices.extend(lounge_devices(id)),
        "Bedroom" => devices.push(position_device(
            id,
            "Blinds",
            CapabilityKind::CoverPosition,
            100.0,
        )),
        "Kitchen" => devices.push(position_device(
            id,
            "Water Valve",
            CapabilityKind::ValvePosition,
            100.0,
        )),
        "Outside" => devices.push(robot_mower(id)),
        _ => {}
    }
    if matches!(name, "Bathroom" | "Lounge") {
        devices.push(fan(id));
    }
    Room {
        id,
        area_id: Some(if name == "Outside" {
            exterior_area_id
        } else {
            apartment_area_id
        }),
        name: name.into(),
        devices,
    }
}

fn indoor_basics(room_id: Uuid, room_name: &str) -> Vec<Device> {
    vec![
        light(
            room_id,
            if room_name == "Lounge" {
                "Ceiling Lights"
            } else {
                "Lights"
            },
        ),
        presence(room_id),
        climate(room_id, room_name),
    ]
}

fn climate(room_id: Uuid, room_name: &str) -> Device {
    device(
        room_id,
        "Climate",
        vec![cap(
            CapabilityKind::TargetTemperature,
            "Target temperature",
            CapabilityValue::Number(if room_name == "Bedroom" { 19.0 } else { 21.0 }),
            Some("°C"),
            true,
        )],
    )
}

fn lounge_devices(room_id: Uuid) -> Vec<Device> {
    vec![
        light(room_id, "Floor Lamp"),
        light(room_id, "TV Backlight"),
        energy_monitor(room_id),
        doorbell(room_id),
        robot_cleaner(room_id),
        front_door(room_id),
    ]
}

fn energy_monitor(room_id: Uuid) -> Device {
    let mut device = device(
        room_id,
        "Energy Monitor",
        vec![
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
    );
    device.metadata.energy_role = Some(EnergyRole::Grid);
    device
}

fn doorbell(room_id: Uuid) -> Device {
    device(
        room_id,
        "Doorbell",
        vec![cap(
            CapabilityKind::ButtonEvent,
            "Button event",
            CapabilityValue::Text("idle".into()),
            None,
            false,
        )],
    )
}

fn robot_cleaner(room_id: Uuid) -> Device {
    let areas = Capability {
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
    };
    let mut device = device(
        room_id,
        "Robot Cleaner",
        vec![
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
            areas,
            cap(
                CapabilityKind::Battery,
                "Charge",
                CapabilityValue::Number(86.0),
                Some("%"),
                false,
            ),
        ],
    );
    virtual_identity(&mut device, "Orbit");
    device
}

fn front_door(room_id: Uuid) -> Device {
    device(
        room_id,
        "Front Door",
        vec![cap(
            CapabilityKind::Lock,
            "Locked",
            CapabilityValue::Boolean(true),
            None,
            true,
        )],
    )
}

fn fan(room_id: Uuid) -> Device {
    let mut device = device(
        room_id,
        "Fan",
        vec![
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
    );
    device.metadata.energy_role = Some(EnergyRole::Load);
    device
}

fn robot_mower(room_id: Uuid) -> Device {
    let mut device = device(
        room_id,
        "Robot Mower",
        vec![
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
    );
    virtual_identity(&mut device, "Meadow");
    device
}

fn device(room_id: Uuid, name: &str, capabilities: Vec<Capability>) -> Device {
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room_id),
        name: name.into(),
        available: true,
        capabilities,
        metadata: DeviceMetadata::default(),
    }
}

fn virtual_identity(device: &mut Device, model: &str) {
    device.metadata.protocol = Some("virtual".into());
    device.metadata.integration = Some("virtual".into());
    device.metadata.manufacturer = Some("Haven Labs".into());
    device.metadata.model = Some(model.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_expected_rooms_and_automation_targets() {
        let home = build();

        assert_eq!(home.rooms.len(), 6);
        assert!(home.rooms.iter().any(|room| room.name == "Outside"));
        assert!(home.rooms.iter().any(|room| {
            room.name == "Lounge"
                && room
                    .devices
                    .iter()
                    .any(|device| device.name == "Robot Cleaner")
        }));
    }
}

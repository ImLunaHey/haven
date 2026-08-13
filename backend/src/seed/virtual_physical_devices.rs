use uuid::Uuid;

use crate::domain::{
    Capability, CapabilityKind, CapabilityValue, Device, DeviceMetadata, EnergyRole, LightColor,
    LightMatrix, LightMatrixTile, LightingEffect, LightingEffectDirection, LightingEffectMode,
    VirtualDeviceTemplate,
};

use super::{cap, light, selectable_cap};

pub(super) fn build(
    template: VirtualDeviceTemplate,
    room_id: Uuid,
    room_names: &[String],
    name: &str,
) -> Option<Device> {
    use VirtualDeviceTemplate::*;
    Some(match template {
        Light => light(room_id, name),
        WallSwitch => super::virtual_wall_switch::build(room_id, name),
        LightStrip => light_strip(room_id, name),
        MatrixLight => matrix_light(room_id, name),
        ClimateSensor => climate_sensor(room_id, name),
        PresenceSensor => presence_sensor(room_id, name),
        SmartPlug => smart_plug(room_id, name),
        Fan => fan(room_id, name),
        Lock => lock(room_id, name),
        ContactSensor => contact_sensor(room_id, name),
        Camera => camera(room_id, name),
        RobotVacuum => robot_vacuum(room_id, room_names, name),
        RobotMower => robot_mower(room_id, name),
        EnergyMeter => energy_meter(room_id, name),
        _ => return None,
    })
}

fn matrix_light(room_id: Uuid, name: &str) -> Device {
    let colors = (0..16)
        .map(|index| LightColor {
            hue: f64::from(index) * 22.5,
            saturation: 75.0,
            brightness: 55.0,
            kelvin: 3_500,
        })
        .collect::<Vec<_>>();
    let palette = colors.iter().take(6).cloned().collect();
    device(
        room_id,
        name,
        vec![
            cap(
                CapabilityKind::Switch,
                "Power",
                CapabilityValue::Boolean(true),
                None,
                true,
            ),
            cap(
                CapabilityKind::LightMatrix,
                "Light matrix",
                CapabilityValue::LightMatrix(LightMatrix {
                    tiles: vec![
                        LightMatrixTile {
                            index: 0,
                            width: 4,
                            height: 4,
                            x: -0.5,
                            y: 0.0,
                            colors: colors.clone(),
                        },
                        LightMatrixTile {
                            index: 1,
                            width: 4,
                            height: 4,
                            x: 0.5,
                            y: 0.0,
                            colors,
                        },
                    ],
                }),
                None,
                true,
            ),
            effect_cap(
                LightingEffect {
                    mode: LightingEffectMode::Off,
                    speed_ms: 4_000,
                    remaining_seconds: 0,
                    direction: None,
                    palette,
                },
                &[
                    "off",
                    "morph",
                    "flame",
                    "sky_sunrise",
                    "sky_sunset",
                    "sky_clouds",
                ],
            ),
        ],
    )
}

fn light_strip(room_id: Uuid, name: &str) -> Device {
    let colors = (0..16)
        .map(|index| LightColor {
            hue: f64::from(index) * 22.5,
            saturation: 75.0,
            brightness: 55.0,
            kelvin: 3_500,
        })
        .collect();
    device(
        room_id,
        name,
        vec![
            cap(
                CapabilityKind::Switch,
                "Power",
                CapabilityValue::Boolean(true),
                None,
                true,
            ),
            cap(
                CapabilityKind::LightZones,
                "Light zones",
                CapabilityValue::LightColors(colors),
                None,
                true,
            ),
            effect_cap(
                LightingEffect {
                    mode: LightingEffectMode::Off,
                    speed_ms: 3_000,
                    remaining_seconds: 0,
                    direction: Some(LightingEffectDirection::Forward),
                    palette: Vec::new(),
                },
                &["off", "move"],
            ),
        ],
    )
}

fn effect_cap(effect: LightingEffect, options: &[&str]) -> Capability {
    let mut capability = cap(
        CapabilityKind::LightingEffect,
        "Firmware effect",
        CapabilityValue::LightingEffect(effect),
        None,
        true,
    );
    capability.options = options.iter().map(|option| (*option).to_owned()).collect();
    capability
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

fn climate_sensor(room_id: Uuid, name: &str) -> Device {
    device(
        room_id,
        name,
        vec![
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
    )
}

fn presence_sensor(room_id: Uuid, name: &str) -> Device {
    device(
        room_id,
        name,
        vec![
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
    )
}

fn smart_plug(room_id: Uuid, name: &str) -> Device {
    let mut device = device(
        room_id,
        name,
        vec![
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
    );
    device.metadata.energy_role = Some(EnergyRole::Load);
    device
}

fn fan(room_id: Uuid, name: &str) -> Device {
    let mut device = device(
        room_id,
        name,
        vec![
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
    );
    device.metadata.energy_role = Some(EnergyRole::Load);
    device
}

fn lock(room_id: Uuid, name: &str) -> Device {
    device(
        room_id,
        name,
        vec![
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
    )
}

fn contact_sensor(room_id: Uuid, name: &str) -> Device {
    device(
        room_id,
        name,
        vec![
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
    )
}

fn camera(room_id: Uuid, name: &str) -> Device {
    device(
        room_id,
        name,
        vec![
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
    )
}

fn robot_vacuum(room_id: Uuid, room_names: &[String], name: &str) -> Device {
    let areas = Capability {
        options: room_names.to_vec(),
        ..cap(
            CapabilityKind::VacuumAreas,
            "Clean rooms",
            CapabilityValue::TextList(vec![
                room_names.first().cloned().unwrap_or_else(|| "Home".into()),
            ]),
            None,
            true,
        )
    };
    device(
        room_id,
        name,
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
    )
}

fn robot_mower(room_id: Uuid, name: &str) -> Device {
    device(
        room_id,
        name,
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
    )
}

fn energy_meter(room_id: Uuid, name: &str) -> Device {
    let mut device = device(
        room_id,
        name,
        vec![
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
    );
    device.metadata.energy_role = Some(EnergyRole::Grid);
    device
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_light_exercises_typed_panel_control() {
        let device = build(
            VirtualDeviceTemplate::MatrixLight,
            Uuid::new_v4(),
            &[],
            "Panels",
        )
        .expect("device");
        let matrix = device
            .capabilities
            .iter()
            .find(|capability| capability.kind == CapabilityKind::LightMatrix)
            .expect("matrix");
        let CapabilityValue::LightMatrix(matrix) = &matrix.value else {
            panic!("typed matrix")
        };
        assert_eq!(matrix.tiles.len(), 2);
        assert_eq!(
            matrix
                .tiles
                .iter()
                .map(|tile| tile.colors.len())
                .sum::<usize>(),
            32
        );
        assert!(device.capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::LightingEffect
                && capability.options.contains(&"morph".into())
        }));
    }

    #[test]
    fn light_strip_exercises_zones_and_move_effects() {
        let device = build(
            VirtualDeviceTemplate::LightStrip,
            Uuid::new_v4(),
            &[],
            "Strip",
        )
        .expect("device");
        assert!(device.capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::LightZones
                && matches!(&capability.value, CapabilityValue::LightColors(colors) if colors.len() == 16)
        }));
        assert!(device.capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::LightingEffect
                && capability.options == vec!["off".to_owned(), "move".to_owned()]
        }));
    }

    #[test]
    fn vacuum_exposes_commands_and_configured_rooms() {
        let rooms = vec!["Lounge".into(), "Kitchen".into()];
        let device = build(
            VirtualDeviceTemplate::RobotVacuum,
            Uuid::new_v4(),
            &rooms,
            "Vacuum",
        )
        .unwrap();

        assert!(device.capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::VacuumCommand && capability.writable
        }));
        assert!(device.capabilities.iter().any(|capability| {
            capability.kind == CapabilityKind::VacuumAreas && capability.options == rooms
        }));
    }
}

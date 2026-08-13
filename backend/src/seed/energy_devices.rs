use uuid::Uuid;

use crate::domain::{CapabilityKind, CapabilityValue, Device, DeviceMetadata, EnergyRole, Home};

use super::cap;

pub fn ensure_energy_devices(home: &mut Home) {
    tag_load_devices(home);
    ensure_seeded_loads(home);
    ensure_solar(home);
    ensure_battery(home);
}

fn tag_load_devices(home: &mut Home) {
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
}

fn ensure_seeded_loads(home: &mut Home) {
    for (room_name, device_name, watts, energy_kwh) in [
        ("Kitchen", "Refrigerator", 94.0, 0.84),
        ("Office", "Network Rack", 72.0, 0.63),
        ("Lounge", "Entertainment", 38.0, 0.32),
    ] {
        let Some(room) = home.rooms.iter_mut().find(|room| room.name == room_name) else {
            continue;
        };
        if let Some(device) = room
            .devices
            .iter_mut()
            .find(|device| device.name == device_name)
        {
            update_energy_if_empty(device, energy_kwh);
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

fn update_energy_if_empty(device: &mut Device, energy_kwh: f64) {
    if let Some(capability) = device
        .capabilities
        .iter_mut()
        .find(|capability| capability.kind == CapabilityKind::Energy)
        && capability.value.number().is_some_and(|value| value < 0.1)
    {
        capability.value = CapabilityValue::Number(energy_kwh);
    }
}

fn ensure_solar(home: &mut Home) {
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
}

fn ensure_battery(home: &mut Home) {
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
        room_id: Some(room_id),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_energy_devices_is_idempotent() {
        let (mut home, _, _) = super::super::seed();
        ensure_energy_devices(&mut home);
        let first_count = home
            .rooms
            .iter()
            .map(|room| room.devices.len())
            .sum::<usize>();

        ensure_energy_devices(&mut home);

        assert_eq!(
            home.rooms
                .iter()
                .map(|room| room.devices.len())
                .sum::<usize>(),
            first_count
        );
    }
}

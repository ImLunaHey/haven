use std::collections::{HashMap, HashSet};

use chrono::Utc;
use uuid::Uuid;

use crate::domain::{
    Capability, CapabilityKind, Device, EnergyBreakdown, EnergyOverview, EnergyRole, EnergySource,
    Home,
};

#[derive(Clone)]
pub(crate) struct PoeEnergyLoad {
    pub(crate) id: Uuid,
    pub(crate) address: String,
    pub(crate) name: String,
    pub(crate) power_w: f64,
    pub(crate) room_id: Uuid,
    pub(crate) room_name: String,
}

pub(crate) fn capability_number(
    device: &Device,
    kind: CapabilityKind,
) -> Option<(&Capability, f64)> {
    device
        .capabilities
        .iter()
        .find(|capability| capability.kind == kind)
        .and_then(|capability| capability.value.number().map(|value| (capability, value)))
}

pub(crate) fn power_in_watts(capability: &Capability, value: f64) -> f64 {
    match capability.unit.as_deref() {
        Some("kW") => value * 1_000.0,
        Some("mW") => value / 1_000.0,
        _ => value,
    }
}

fn energy_in_kwh(capability: &Capability, value: f64) -> f64 {
    match capability.unit.as_deref() {
        Some("Wh") => value / 1_000.0,
        Some("MWh") => value * 1_000.0,
        _ => value,
    }
}

#[cfg(test)]
fn build_energy_overview(home: &Home) -> EnergyOverview {
    build_energy_overview_with_poe(home, &[])
}

pub(crate) fn build_energy_overview_with_poe(
    home: &Home,
    poe_loads: &[PoeEnergyLoad],
) -> EnergyOverview {
    let mut sources = Vec::new();
    let mut devices = Vec::new();
    let mut room_totals = HashMap::<Uuid, (String, f64, f64, bool)>::new();
    let mut solar_generation_w = 0.0;
    let mut grid_power_w = 0.0;
    let mut battery_power_w = 0.0;
    let mut battery_charge_percent = None;
    let mut load_energy_kwh = 0.0;
    let mut load_energy_known = false;
    let mut grid_energy_kwh = 0.0;

    for room in &home.rooms {
        for device in &room.devices {
            let Some((power_capability, raw_power)) =
                capability_number(device, CapabilityKind::Power)
            else {
                continue;
            };
            let power_w = if device.available {
                power_in_watts(power_capability, raw_power)
            } else {
                0.0
            };
            let energy_today_kwh = capability_number(device, CapabilityKind::Energy)
                .map(|(capability, value)| energy_in_kwh(capability, value));
            let role = device.metadata.energy_role.unwrap_or(EnergyRole::Load);

            match role {
                EnergyRole::Load => {
                    if let Some(energy) = energy_today_kwh {
                        load_energy_kwh += energy;
                        load_energy_known = true;
                    }
                    devices.push(EnergyBreakdown {
                        id: device.id,
                        name: device.name.clone(),
                        power_w: power_w.max(0.0),
                        energy_today_kwh,
                        share_percent: 0.0,
                    });
                    let entry = room_totals
                        .entry(room.id)
                        .or_insert_with(|| (room.name.clone(), 0.0, 0.0, false));
                    entry.1 += power_w.max(0.0);
                    if let Some(energy) = energy_today_kwh {
                        entry.2 += energy;
                        entry.3 = true;
                    }
                }
                EnergyRole::Solar => solar_generation_w += power_w.max(0.0),
                EnergyRole::Grid => {
                    grid_power_w += power_w;
                    grid_energy_kwh += energy_today_kwh.unwrap_or(0.0);
                }
                EnergyRole::Battery => {
                    battery_power_w += power_w;
                    battery_charge_percent =
                        capability_number(device, CapabilityKind::Battery).map(|(_, value)| value);
                }
            }

            if role != EnergyRole::Load {
                sources.push(EnergySource {
                    device_id: device.id,
                    capability_id: power_capability.id,
                    name: device.name.clone(),
                    role,
                    power_w,
                    energy_today_kwh,
                    charge_percent: capability_number(device, CapabilityKind::Battery)
                        .map(|(_, value)| value),
                    available: device.available,
                });
            }
        }
    }

    let claimed_addresses = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter_map(|device| device.metadata.address.as_deref())
        .collect::<HashSet<_>>();
    for load in poe_loads
        .iter()
        .filter(|load| !claimed_addresses.contains(load.address.as_str()))
    {
        devices.push(EnergyBreakdown {
            id: load.id,
            name: load.name.clone(),
            power_w: load.power_w.max(0.0),
            energy_today_kwh: None,
            share_percent: 0.0,
        });
        let entry = room_totals
            .entry(load.room_id)
            .or_insert_with(|| (load.room_name.clone(), 0.0, 0.0, false));
        entry.1 += load.power_w.max(0.0);
    }

    let home_consumption_w = devices.iter().map(|device| device.power_w).sum::<f64>();
    let denominator = home_consumption_w.max(1.0);
    for device in &mut devices {
        device.share_percent = device.power_w / denominator * 100.0;
    }
    devices.sort_by(|left, right| right.power_w.total_cmp(&left.power_w));
    let mut rooms = room_totals
        .into_iter()
        .map(
            |(id, (name, power_w, energy, energy_known))| EnergyBreakdown {
                id,
                name,
                power_w,
                energy_today_kwh: energy_known.then_some(energy),
                share_percent: power_w / denominator * 100.0,
            },
        )
        .collect::<Vec<_>>();
    rooms.sort_by(|left, right| right.power_w.total_cmp(&left.power_w));

    EnergyOverview {
        generated_at: Utc::now(),
        home_consumption_w,
        solar_generation_w,
        grid_import_w: grid_power_w.max(0.0),
        grid_export_w: (-grid_power_w).max(0.0),
        battery_power_w,
        battery_charge_percent,
        energy_today_kwh: if load_energy_known {
            load_energy_kwh
        } else {
            grid_energy_kwh
        },
        self_sufficiency_percent: (home_consumption_w > 0.0).then_some(
            ((solar_generation_w + battery_power_w.max(0.0)) / home_consumption_w * 100.0)
                .clamp(0.0, 100.0),
        ),
        sources,
        devices,
        rooms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::*, seed};

    #[test]
    fn energy_overview_includes_generation_storage_and_load_breakdowns() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        let overview = build_energy_overview(&home);
        assert!(
            overview
                .sources
                .iter()
                .any(|source| source.role == EnergyRole::Solar)
        );
        assert!(
            overview
                .sources
                .iter()
                .any(|source| source.role == EnergyRole::Battery)
        );
        assert!(!overview.devices.is_empty());
        assert!(!overview.rooms.is_empty());
        assert!(overview.home_consumption_w > 0.0);
        assert!(overview.battery_charge_percent.is_some());
        let device_total = overview
            .devices
            .iter()
            .map(|device| device.power_w)
            .sum::<f64>();
        assert!((device_total - overview.home_consumption_w).abs() < 0.01);
    }

    #[test]
    fn energy_overview_normalizes_power_units() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        let grid = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.energy_role == Some(EnergyRole::Grid))
            .expect("grid meter");
        let power = grid
            .capabilities
            .iter_mut()
            .find(|capability| capability.kind == CapabilityKind::Power)
            .expect("grid power");
        power.unit = Some("kW".into());
        power.value = CapabilityValue::Number(1.5);
        let overview = build_energy_overview(&home);
        assert_eq!(overview.grid_import_w, 1_500.0);
    }
}

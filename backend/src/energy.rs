use std::collections::{HashMap, HashSet};

use chrono::Utc;
use uuid::Uuid;

use crate::domain::{
    Capability, CapabilityKind, CapabilityStateClass, Device, EnergyBreakdown, EnergyOverview,
    EnergyRole, EnergySource, Home,
};

mod daily;
pub(crate) use daily::totals as daily_totals;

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
    build_energy_overview_with_poe(home, &[], &HashMap::new())
}

pub(crate) fn build_energy_overview_with_poe(
    home: &Home,
    poe_loads: &[PoeEnergyLoad],
    daily_energy: &HashMap<Uuid, f64>,
) -> EnergyOverview {
    let mut accumulator = EnergyAccumulator::default();
    for room in &home.rooms {
        for device in &room.devices {
            accumulator.add_device(room.id, &room.name, device, daily_energy);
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
        accumulator.add_poe_load(load);
    }
    accumulator.finish()
}

type RoomTotal = (String, f64, f64, bool);

#[derive(Default)]
struct EnergyAccumulator {
    sources: Vec<EnergySource>,
    devices: Vec<EnergyBreakdown>,
    room_totals: HashMap<Uuid, RoomTotal>,
    solar_generation_w: f64,
    grid_power_w: f64,
    battery_power_w: f64,
    battery_charge_percent: Option<f64>,
    load_energy_kwh: f64,
    load_energy_known: bool,
    grid_energy_kwh: f64,
}

impl EnergyAccumulator {
    fn add_device(
        &mut self,
        room_id: Uuid,
        room_name: &str,
        device: &Device,
        daily_energy: &HashMap<Uuid, f64>,
    ) {
        let Some((power_capability, raw_power)) = capability_number(device, CapabilityKind::Power)
        else {
            return;
        };
        let power_w = if device.available {
            power_in_watts(power_capability, raw_power)
        } else {
            0.0
        };
        let energy_today_kwh =
            capability_number(device, CapabilityKind::Energy).and_then(|(capability, value)| {
                daily_energy
                    .get(&capability.id)
                    .copied()
                    .map(|daily| energy_in_kwh(capability, daily))
                    .or_else(|| {
                        (!matches!(
                            capability.state_class.as_ref(),
                            Some(CapabilityStateClass::TotalIncreasing)
                        ))
                        .then(|| energy_in_kwh(capability, value))
                    })
            });
        let charge_percent =
            capability_number(device, CapabilityKind::Battery).map(|(_, value)| value);
        let role = device.metadata.energy_role.unwrap_or(EnergyRole::Load);

        match role {
            EnergyRole::Load => {
                self.add_device_load(room_id, room_name, device, power_w, energy_today_kwh)
            }
            EnergyRole::Solar => self.solar_generation_w += power_w.max(0.0),
            EnergyRole::Grid => {
                self.grid_power_w += power_w;
                self.grid_energy_kwh += energy_today_kwh.unwrap_or_default();
            }
            EnergyRole::Battery => {
                self.battery_power_w += power_w;
                self.battery_charge_percent = charge_percent;
            }
        }
        if role != EnergyRole::Load {
            self.sources.push(EnergySource {
                device_id: device.id,
                capability_id: power_capability.id,
                name: device.name.clone(),
                role,
                power_w,
                energy_today_kwh,
                charge_percent,
                available: device.available,
            });
        }
    }

    fn add_device_load(
        &mut self,
        room_id: Uuid,
        room_name: &str,
        device: &Device,
        power_w: f64,
        energy_today_kwh: Option<f64>,
    ) {
        if let Some(energy) = energy_today_kwh {
            self.load_energy_kwh += energy;
            self.load_energy_known = true;
        }
        self.devices.push(EnergyBreakdown {
            id: device.id,
            name: device.name.clone(),
            power_w: power_w.max(0.0),
            energy_today_kwh,
            share_percent: 0.0,
        });
        self.add_room_load(room_id, room_name, power_w, energy_today_kwh);
    }

    fn add_poe_load(&mut self, load: &PoeEnergyLoad) {
        self.devices.push(EnergyBreakdown {
            id: load.id,
            name: load.name.clone(),
            power_w: load.power_w.max(0.0),
            energy_today_kwh: None,
            share_percent: 0.0,
        });
        self.add_room_load(load.room_id, &load.room_name, load.power_w, None);
    }

    fn add_room_load(
        &mut self,
        room_id: Uuid,
        room_name: &str,
        power_w: f64,
        energy_today_kwh: Option<f64>,
    ) {
        let entry = self
            .room_totals
            .entry(room_id)
            .or_insert_with(|| (room_name.into(), 0.0, 0.0, false));
        entry.1 += power_w.max(0.0);
        if let Some(energy) = energy_today_kwh {
            entry.2 += energy;
            entry.3 = true;
        }
    }

    fn finish(mut self) -> EnergyOverview {
        let home_consumption_w = self
            .devices
            .iter()
            .map(|device| device.power_w)
            .sum::<f64>();
        let denominator = home_consumption_w.max(1.0);
        for device in &mut self.devices {
            device.share_percent = device.power_w / denominator * 100.0;
        }
        self.devices
            .sort_by(|left, right| right.power_w.total_cmp(&left.power_w));
        let mut rooms = room_breakdowns(self.room_totals, denominator);
        rooms.sort_by(|left, right| right.power_w.total_cmp(&left.power_w));

        EnergyOverview {
            generated_at: Utc::now(),
            home_consumption_w,
            solar_generation_w: self.solar_generation_w,
            grid_import_w: self.grid_power_w.max(0.0),
            grid_export_w: (-self.grid_power_w).max(0.0),
            battery_power_w: self.battery_power_w,
            battery_charge_percent: self.battery_charge_percent,
            energy_today_kwh: if self.load_energy_known {
                self.load_energy_kwh
            } else {
                self.grid_energy_kwh
            },
            self_sufficiency_percent: (home_consumption_w > 0.0).then_some(
                ((self.solar_generation_w + self.battery_power_w.max(0.0)) / home_consumption_w
                    * 100.0)
                    .clamp(0.0, 100.0),
            ),
            sources: self.sources,
            devices: self.devices,
            rooms,
        }
    }
}

fn room_breakdowns(
    room_totals: HashMap<Uuid, RoomTotal>,
    denominator: f64,
) -> Vec<EnergyBreakdown> {
    room_totals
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
        .collect()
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

    #[test]
    fn unclaimed_poe_ports_feed_energy_without_becoming_devices() {
        let home = seed::seed().0;
        let room = home.rooms[0].clone();
        let load = PoeEnergyLoad {
            id: Uuid::new_v4(),
            address: "unifi-poe:switch:1".into(),
            name: "Balcony camera".into(),
            power_w: 4.2,
            room_id: room.id,
            room_name: room.name.clone(),
        };
        let overview = build_energy_overview_with_poe(&home, &[load], &HashMap::new());
        assert!(
            overview
                .devices
                .iter()
                .any(|device| device.name == "Balcony camera" && device.power_w == 4.2)
        );
        assert!(
            overview
                .rooms
                .iter()
                .any(|energy_room| energy_room.id == room.id && energy_room.power_w >= 4.2)
        );
    }
}

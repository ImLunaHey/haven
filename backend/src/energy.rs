use std::collections::{HashMap, HashSet};

use chrono::Utc;
use uuid::Uuid;

use crate::{
    config::EnergyConfig,
    domain::{
        Capability, CapabilityKind, CapabilityStateClass, Device, EnergyBreakdown, EnergyOverview,
        EnergyRole, EnergySource, Home,
    },
};

mod daily;
mod estimate;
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
    build_energy_overview_with_poe(home, &[], &HashMap::new(), &EnergyConfig::default())
}

pub(crate) fn build_energy_overview_with_poe(
    home: &Home,
    poe_loads: &[PoeEnergyLoad],
    daily_energy: &HashMap<Uuid, f64>,
    estimates: &EnergyConfig,
) -> EnergyOverview {
    let mut accumulator = EnergyAccumulator::default();
    for room in &home.rooms {
        for device in &room.devices {
            accumulator.add_device(room.id, &room.name, device, daily_energy, estimates);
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

struct RoomTotal {
    name: String,
    measured_power_w: f64,
    estimated_power_w: f64,
    energy_kwh: f64,
    energy_known: bool,
}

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
        estimates: &EnergyConfig,
    ) {
        let measured_power = capability_number(device, CapabilityKind::Power);
        let measured_power_w = measured_power
            .map(|(capability, value)| {
                if device.available {
                    power_in_watts(capability, value)
                } else {
                    0.0
                }
            })
            .unwrap_or_default();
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
            EnergyRole::Load => match measured_power {
                Some(_) => self.add_device_load(
                    room_id,
                    room_name,
                    device,
                    measured_power_w,
                    0.0,
                    energy_today_kwh,
                ),
                None => {
                    if let Some(estimated) = estimate::load(device, estimates) {
                        self.add_device_load(
                            room_id,
                            room_name,
                            device,
                            0.0,
                            estimated.power_w,
                            energy_today_kwh,
                        );
                    }
                }
            },
            EnergyRole::Solar => self.solar_generation_w += measured_power_w.max(0.0),
            EnergyRole::Grid => {
                self.grid_power_w += measured_power_w;
                self.grid_energy_kwh += energy_today_kwh.unwrap_or_default();
            }
            EnergyRole::Battery => {
                self.battery_power_w += measured_power_w;
                self.battery_charge_percent = charge_percent;
            }
        }
        if role != EnergyRole::Load
            && let Some((power_capability, _)) = measured_power
        {
            self.sources.push(EnergySource {
                device_id: device.id,
                capability_id: power_capability.id,
                name: device.name.clone(),
                role,
                power_w: measured_power_w,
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
        measured_power_w: f64,
        estimated_power_w: f64,
        energy_today_kwh: Option<f64>,
    ) {
        if let Some(energy) = energy_today_kwh {
            self.load_energy_kwh += energy;
            self.load_energy_known = true;
        }
        self.devices.push(EnergyBreakdown {
            id: device.id,
            name: device.name.clone(),
            power_w: measured_power_w.max(0.0) + estimated_power_w.max(0.0),
            measured_power_w: measured_power_w.max(0.0),
            estimated_power_w: estimated_power_w.max(0.0),
            energy_today_kwh,
            share_percent: 0.0,
        });
        self.add_room_load(
            room_id,
            room_name,
            measured_power_w,
            estimated_power_w,
            energy_today_kwh,
        );
    }

    fn add_poe_load(&mut self, load: &PoeEnergyLoad) {
        self.devices.push(EnergyBreakdown {
            id: load.id,
            name: load.name.clone(),
            power_w: load.power_w.max(0.0),
            measured_power_w: load.power_w.max(0.0),
            estimated_power_w: 0.0,
            energy_today_kwh: None,
            share_percent: 0.0,
        });
        self.add_room_load(load.room_id, &load.room_name, load.power_w, 0.0, None);
    }

    fn add_room_load(
        &mut self,
        room_id: Uuid,
        room_name: &str,
        measured_power_w: f64,
        estimated_power_w: f64,
        energy_today_kwh: Option<f64>,
    ) {
        let entry = self
            .room_totals
            .entry(room_id)
            .or_insert_with(|| RoomTotal {
                name: room_name.into(),
                measured_power_w: 0.0,
                estimated_power_w: 0.0,
                energy_kwh: 0.0,
                energy_known: false,
            });
        entry.measured_power_w += measured_power_w.max(0.0);
        entry.estimated_power_w += estimated_power_w.max(0.0);
        if let Some(energy) = energy_today_kwh {
            entry.energy_kwh += energy;
            entry.energy_known = true;
        }
    }

    fn finish(mut self) -> EnergyOverview {
        let measured_consumption_w = self
            .devices
            .iter()
            .map(|device| device.measured_power_w)
            .sum::<f64>();
        let estimated_consumption_w = self
            .devices
            .iter()
            .map(|device| device.estimated_power_w)
            .sum::<f64>();
        let home_consumption_w = measured_consumption_w + estimated_consumption_w;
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
            measured_consumption_w,
            estimated_consumption_w,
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
        .map(|(id, total)| EnergyBreakdown {
            id,
            name: total.name,
            power_w: total.measured_power_w + total.estimated_power_w,
            measured_power_w: total.measured_power_w,
            estimated_power_w: total.estimated_power_w,
            energy_today_kwh: total.energy_known.then_some(total.energy_kwh),
            share_percent: (total.measured_power_w + total.estimated_power_w) / denominator * 100.0,
        })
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
        let overview = build_energy_overview_with_poe(
            &home,
            &[load],
            &HashMap::new(),
            &EnergyConfig::default(),
        );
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

    #[test]
    fn unmetered_lights_are_included_as_labelled_estimates() {
        let mut home = seed::seed().0;
        let light = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.name.to_lowercase().contains("light"))
            .expect("seed light");
        light
            .capabilities
            .retain(|capability| capability.kind != CapabilityKind::Power);
        let light_id = light.id;
        let overview = build_energy_overview(&home);
        let estimated_light = overview
            .devices
            .iter()
            .find(|device| device.id == light_id)
            .expect("seed light estimate");

        assert_eq!(estimated_light.measured_power_w, 0.0);
        assert!(estimated_light.estimated_power_w > 0.0);
        assert!(overview.estimated_consumption_w >= estimated_light.estimated_power_w);
    }

    #[test]
    fn a_real_power_meter_always_wins_over_an_estimate() {
        let mut home = seed::seed().0;
        let light = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.name.to_lowercase().contains("light"))
            .expect("seed light");
        let power = light
            .capabilities
            .iter_mut()
            .find(|capability| capability.kind == CapabilityKind::Power)
            .expect("seed light power");
        power.value = CapabilityValue::Number(6.25);
        let light_id = light.id;

        let overview = build_energy_overview(&home);
        let load = overview
            .devices
            .iter()
            .find(|device| device.id == light_id)
            .expect("metered light load");

        assert_eq!(load.measured_power_w, 6.25);
        assert_eq!(load.estimated_power_w, 0.0);
        assert_eq!(load.power_w, 6.25);
    }
}

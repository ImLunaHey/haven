use std::collections::{HashMap, HashSet};

use chrono::Utc;
use uuid::Uuid;

use crate::{
    config::{EnergyConfig, EnergyMeterLinkConfig},
    domain::{
        Capability, CapabilityKind, CapabilityStateClass, Device, EnergyBreakdown, EnergyOverview,
        EnergyRole, EnergySource,
    },
};

use super::{capability_number, estimate, power_in_watts, topology};

#[derive(Clone)]
pub(crate) struct PoeEnergyLoad {
    pub(crate) id: Uuid,
    pub(crate) address: String,
    pub(crate) name: String,
    pub(crate) power_w: f64,
    pub(crate) room_id: Uuid,
    pub(crate) room_name: String,
}

struct LoadMetadata {
    room_id: Uuid,
    room_name: String,
    available: bool,
    has_power_meter: bool,
}

struct LoadReading {
    measured_power_w: f64,
    estimated_power_w: f64,
    energy_today_kwh: Option<f64>,
    has_power_meter: bool,
}

#[derive(Default)]
pub(super) struct EnergyAccumulator {
    sources: Vec<EnergySource>,
    devices: Vec<EnergyBreakdown>,
    load_metadata: HashMap<Uuid, LoadMetadata>,
    solar_generation_w: f64,
    grid_power_w: f64,
    grid_power_metered: bool,
    battery_power_w: f64,
    battery_charge_percent: Option<f64>,
    load_energy_kwh: f64,
    load_energy_known: bool,
    grid_energy_kwh: f64,
    grid_energy_known: bool,
}

impl EnergyAccumulator {
    pub(super) fn add_device(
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
        let energy_today_kwh = device_energy_today(device, daily_energy);
        let charge_percent =
            capability_number(device, CapabilityKind::Battery).map(|(_, value)| value);
        let role = device.metadata.energy_role.unwrap_or(EnergyRole::Load);

        match role {
            EnergyRole::Load => match measured_power {
                Some(_) => self.add_device_load(
                    room_id,
                    room_name,
                    device,
                    LoadReading {
                        measured_power_w,
                        estimated_power_w: 0.0,
                        energy_today_kwh,
                        has_power_meter: true,
                    },
                ),
                None => {
                    if let Some(estimated) = estimate::load(device, estimates) {
                        self.add_device_load(
                            room_id,
                            room_name,
                            device,
                            LoadReading {
                                measured_power_w: 0.0,
                                estimated_power_w: estimated.power_w,
                                energy_today_kwh,
                                has_power_meter: false,
                            },
                        );
                    }
                }
            },
            EnergyRole::Solar => self.solar_generation_w += measured_power_w.max(0.0),
            EnergyRole::Grid => {
                self.grid_power_w += measured_power_w;
                self.grid_power_metered |= measured_power.is_some();
                if let Some(energy) = energy_today_kwh {
                    self.grid_energy_kwh += energy;
                    self.grid_energy_known = true;
                }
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
        reading: LoadReading,
    ) {
        if let Some(energy) = reading.energy_today_kwh {
            self.load_energy_kwh += energy;
            self.load_energy_known = true;
        }
        self.devices.push(EnergyBreakdown {
            id: device.id,
            name: device.name.clone(),
            power_w: reading.measured_power_w.max(0.0) + reading.estimated_power_w.max(0.0),
            measured_power_w: reading.measured_power_w.max(0.0),
            estimated_power_w: reading.estimated_power_w.max(0.0),
            energy_today_kwh: reading.energy_today_kwh,
            share_percent: 0.0,
            home_contribution_w: 0.0,
            parent_device_id: None,
            parent_device_name: None,
            downstream_unmetered_w: 0.0,
            metering_warning: None,
        });
        self.load_metadata.insert(
            device.id,
            LoadMetadata {
                room_id,
                room_name: room_name.into(),
                available: device.available,
                has_power_meter: reading.has_power_meter,
            },
        );
    }

    pub(super) fn add_poe_load(&mut self, load: &PoeEnergyLoad) {
        self.devices.push(EnergyBreakdown {
            id: load.id,
            name: load.name.clone(),
            power_w: load.power_w.max(0.0),
            measured_power_w: load.power_w.max(0.0),
            estimated_power_w: 0.0,
            energy_today_kwh: None,
            share_percent: 0.0,
            home_contribution_w: 0.0,
            parent_device_id: None,
            parent_device_name: None,
            downstream_unmetered_w: 0.0,
            metering_warning: None,
        });
        self.load_metadata.insert(
            load.id,
            LoadMetadata {
                room_id: load.room_id,
                room_name: load.room_name.clone(),
                available: true,
                has_power_meter: true,
            },
        );
    }

    pub(super) fn finish(mut self, links: &[EnergyMeterLinkConfig]) -> EnergyOverview {
        let meter_topology =
            topology::resolve(&meter_readings(&self.devices, &self.load_metadata), links);
        let measured_consumption_w = meter_topology.measured_power_w;
        let estimated_consumption_w = meter_topology.estimated_power_w;
        let home_consumption_w = meter_topology.home_power_w;
        let grid_power_w = if self.grid_power_metered {
            self.grid_power_w
        } else {
            home_consumption_w - self.solar_generation_w - self.battery_power_w
        };
        let denominator = home_consumption_w.max(1.0);
        annotate_devices(&mut self.devices, &meter_topology, denominator);
        self.devices.sort_by(|left, right| {
            right
                .home_contribution_w
                .total_cmp(&left.home_contribution_w)
        });
        let mut rooms = room_breakdowns(
            &self.devices,
            &self.load_metadata,
            &meter_topology.contributions_w,
            denominator,
        );
        rooms.sort_by(|left, right| right.power_w.total_cmp(&left.power_w));

        EnergyOverview {
            generated_at: Utc::now(),
            home_consumption_w,
            measured_consumption_w,
            estimated_consumption_w,
            solar_generation_w: self.solar_generation_w,
            grid_import_w: grid_power_w.max(0.0),
            grid_export_w: (-grid_power_w).max(0.0),
            grid_power_calculated: !self.grid_power_metered,
            battery_power_w: self.battery_power_w,
            battery_charge_percent: self.battery_charge_percent,
            energy_today_kwh: if meter_topology.energy_known {
                Some(meter_topology.energy_today_kwh)
            } else if self.load_energy_known {
                Some(self.load_energy_kwh)
            } else if self.grid_energy_known {
                Some(self.grid_energy_kwh)
            } else {
                None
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

fn energy_in_kwh(capability: &Capability, value: f64) -> f64 {
    match capability.unit.as_deref() {
        Some("Wh") => value / 1_000.0,
        Some("MWh") => value * 1_000.0,
        _ => value,
    }
}

fn device_energy_today(device: &Device, daily_energy: &HashMap<Uuid, f64>) -> Option<f64> {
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
    })
}

fn meter_readings(
    devices: &[EnergyBreakdown],
    metadata: &HashMap<Uuid, LoadMetadata>,
) -> Vec<topology::MeterReading> {
    devices
        .iter()
        .filter_map(|device| {
            metadata.get(&device.id).map(|info| topology::MeterReading {
                id: device.id,
                power_w: device.power_w,
                estimated_power_w: device.estimated_power_w,
                energy_today_kwh: device.energy_today_kwh,
                available: info.available,
                has_power_meter: info.has_power_meter,
            })
        })
        .collect()
}

fn annotate_devices(
    devices: &mut [EnergyBreakdown],
    topology: &topology::MeterTopology,
    denominator: f64,
) {
    let names = devices
        .iter()
        .map(|device| (device.id, device.name.clone()))
        .collect::<HashMap<_, _>>();
    let parents = topology.parents.values().copied().collect::<HashSet<_>>();
    for device in devices {
        let contribution = topology
            .contributions_w
            .get(&device.id)
            .copied()
            .unwrap_or(device.power_w);
        device.home_contribution_w = contribution;
        device.share_percent = contribution / denominator * 100.0;
        device.parent_device_id = topology.parents.get(&device.id).copied();
        device.parent_device_name = device
            .parent_device_id
            .and_then(|parent| names.get(&parent).cloned());
        device.downstream_unmetered_w = if parents.contains(&device.id) {
            contribution
        } else {
            0.0
        };
        device.metering_warning = topology.warnings.get(&device.id).cloned();
    }
}

fn room_breakdowns(
    devices: &[EnergyBreakdown],
    metadata: &HashMap<Uuid, LoadMetadata>,
    contributions: &HashMap<Uuid, f64>,
    denominator: f64,
) -> Vec<EnergyBreakdown> {
    let mut room_totals = HashMap::<Uuid, (String, f64, f64, f64, bool)>::new();
    for device in devices {
        let Some(info) = metadata.get(&device.id) else {
            continue;
        };
        let contribution = contributions
            .get(&device.id)
            .copied()
            .unwrap_or(device.power_w);
        let measured = if device.measured_power_w > 0.0 {
            contribution
        } else {
            0.0
        };
        let estimated = if device.measured_power_w > 0.0 {
            0.0
        } else {
            contribution
        };
        let energy = device.energy_today_kwh.map(|energy| {
            if device.power_w > 0.0 {
                energy * contribution / device.power_w
            } else {
                0.0
            }
        });
        let total = room_totals
            .entry(info.room_id)
            .or_insert_with(|| (info.room_name.clone(), 0.0, 0.0, 0.0, false));
        total.1 += measured;
        total.2 += estimated;
        if let Some(energy) = energy {
            total.3 += energy;
            total.4 = true;
        }
    }
    room_totals
        .into_iter()
        .map(
            |(id, (name, measured, estimated, energy, energy_known))| EnergyBreakdown {
                id,
                name,
                power_w: measured + estimated,
                measured_power_w: measured,
                estimated_power_w: estimated,
                energy_today_kwh: energy_known.then_some(energy),
                share_percent: (measured + estimated) / denominator * 100.0,
                home_contribution_w: measured + estimated,
                parent_device_id: None,
                parent_device_name: None,
                downstream_unmetered_w: 0.0,
                metering_warning: None,
            },
        )
        .collect()
}

use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::{
    config::EnergyConfig,
    domain::{EnergyOverview, Home},
};

use super::accumulator::{EnergyAccumulator, PoeEnergyLoad};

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
    accumulator.finish(&estimates.meter_links)
}

#[cfg(test)]
fn build_energy_overview(home: &Home) -> EnergyOverview {
    build_energy_overview_with_poe(home, &[], &HashMap::new(), &EnergyConfig::default())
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
        assert!(!overview.grid_power_calculated);
    }

    #[test]
    fn grid_import_is_calculated_from_known_supply_without_a_grid_meter() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        for device in home.rooms.iter_mut().flat_map(|room| &mut room.devices) {
            match device.metadata.energy_role {
                Some(EnergyRole::Grid) => device.capabilities.clear(),
                Some(EnergyRole::Solar) => set_power(device, 40.0),
                Some(EnergyRole::Battery) => set_power(device, 10.0),
                _ => {}
            }
        }

        let overview = build_energy_overview(&home);

        assert!(overview.grid_power_calculated);
        assert!((overview.grid_import_w - (overview.home_consumption_w - 50.0)).abs() < 0.01);
        assert_eq!(overview.grid_export_w, 0.0);
    }

    #[test]
    fn calculated_grid_reports_export_when_known_supply_exceeds_demand() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        for device in home.rooms.iter_mut().flat_map(|room| &mut room.devices) {
            match device.metadata.energy_role {
                Some(EnergyRole::Grid) => device.capabilities.clear(),
                Some(EnergyRole::Solar) => set_power(device, 10_000.0),
                Some(EnergyRole::Battery) => set_power(device, 0.0),
                _ => {}
            }
        }

        let overview = build_energy_overview(&home);

        assert!(overview.grid_power_calculated);
        assert_eq!(overview.grid_import_w, 0.0);
        assert!((overview.grid_export_w - (10_000.0 - overview.home_consumption_w)).abs() < 0.01);
    }

    fn set_power(device: &mut Device, watts: f64) {
        let capability = device
            .capabilities
            .iter_mut()
            .find(|capability| capability.kind == CapabilityKind::Power)
            .expect("power capability");
        capability.value = CapabilityValue::Number(watts);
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

    #[test]
    fn downstream_meter_is_a_breakdown_not_an_additional_home_load() {
        let mut home = seed::seed().0;
        let meter_ids = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .filter(|device| {
                device.metadata.energy_role.unwrap_or(EnergyRole::Load) == EnergyRole::Load
                    && device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::Power)
            })
            .map(|device| device.id)
            .take(2)
            .collect::<Vec<_>>();
        assert_eq!(meter_ids.len(), 2);
        for device in home.rooms.iter_mut().flat_map(|room| &mut room.devices) {
            if device.id == meter_ids[0] {
                set_power(device, 100.0);
            }
            if device.id == meter_ids[1] {
                set_power(device, 40.0);
            }
        }
        let without_link = build_energy_overview(&home);
        let config = EnergyConfig {
            meter_links: vec![crate::config::EnergyMeterLinkConfig {
                parent_device_id: meter_ids[0],
                child_device_id: meter_ids[1],
            }],
            ..EnergyConfig::default()
        };
        let with_link = build_energy_overview_with_poe(&home, &[], &HashMap::new(), &config);

        assert!(
            (without_link.home_consumption_w - with_link.home_consumption_w - 40.0).abs() < 0.01
        );
        let parent = with_link
            .devices
            .iter()
            .find(|device| device.id == meter_ids[0])
            .unwrap();
        let child = with_link
            .devices
            .iter()
            .find(|device| device.id == meter_ids[1])
            .unwrap();
        assert_eq!(parent.downstream_unmetered_w, 60.0);
        assert_eq!(child.parent_device_id, Some(parent.id));
        assert_eq!(child.home_contribution_w, 40.0);
    }
}

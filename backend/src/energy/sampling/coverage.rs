use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::{
    domain::{EnergyOverview, Home},
    energy::PoeEnergyLoad,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SampleCoverage {
    pub(super) complete_power_w: Option<f64>,
    pub(super) known_power_w: Option<f64>,
    pub(super) recorded_percent: Option<f64>,
}

pub(super) struct ScopeCoverage {
    pub(super) home: SampleCoverage,
    pub(super) rooms: HashMap<Uuid, SampleCoverage>,
}

pub(super) fn scopes(
    home: &Home,
    poe_loads: &[PoeEnergyLoad],
    overview: &EnergyOverview,
    device_availability: &HashMap<Uuid, super::SampleAvailability>,
) -> ScopeCoverage {
    let sampled_devices = overview
        .devices
        .iter()
        .map(|device| device.id)
        .collect::<HashSet<_>>();
    let rooms = overview
        .rooms
        .iter()
        .map(|room| {
            let mut availability = home
                .rooms
                .iter()
                .find(|candidate| candidate.id == room.id)
                .map(|candidate| {
                    candidate.devices.iter().filter_map(|device| {
                        sampled_devices
                            .contains(&device.id)
                            .then(|| device_availability.get(&device.id).copied())
                            .flatten()
                    })
                })
                .into_iter()
                .flatten()
                .collect::<Vec<_>>();
            availability.extend(poe_loads.iter().filter(|load| load.room_id == room.id).map(
                |_| super::SampleAvailability {
                    expected_measured: true,
                    missing_measured: false,
                },
            ));
            (room.id, aggregate(room.measured_power_w, availability))
        })
        .collect();
    let home_availability = overview
        .devices
        .iter()
        .filter_map(|device| device_availability.get(&device.id).copied())
        .chain(poe_loads.iter().map(|_| super::SampleAvailability {
            expected_measured: true,
            missing_measured: false,
        }));
    ScopeCoverage {
        home: aggregate(overview.measured_consumption_w, home_availability),
        rooms,
    }
}

pub(super) fn aggregate(
    known_power_w: f64,
    availability: impl IntoIterator<Item = super::SampleAvailability>,
) -> SampleCoverage {
    let (expected, recorded) =
        availability
            .into_iter()
            .fold((0_u32, 0_u32), |(expected, recorded), source| {
                (
                    expected + u32::from(source.expected_measured),
                    recorded + u32::from(source.expected_measured && !source.missing_measured),
                )
            });
    if expected == 0 {
        return SampleCoverage {
            complete_power_w: None,
            known_power_w: None,
            recorded_percent: None,
        };
    }
    SampleCoverage {
        complete_power_w: (recorded == expected).then_some(known_power_w),
        known_power_w: (recorded > 0).then_some(known_power_w),
        recorded_percent: Some(f64::from(recorded) / f64::from(expected) * 100.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn available() -> super::super::SampleAvailability {
        super::super::SampleAvailability {
            expected_measured: true,
            missing_measured: false,
        }
    }

    fn unavailable() -> super::super::SampleAvailability {
        super::super::SampleAvailability {
            expected_measured: true,
            missing_measured: true,
        }
    }

    #[test]
    fn an_unavailable_meter_keeps_other_recorded_load_visible() {
        let coverage = aggregate(42.0, [available(), unavailable()]);

        assert_eq!(coverage.complete_power_w, None);
        assert_eq!(coverage.known_power_w, Some(42.0));
        assert_eq!(coverage.recorded_percent, Some(50.0));
    }

    #[test]
    fn a_complete_set_remains_a_recorded_aggregate() {
        let coverage = aggregate(0.0, [available(), available()]);

        assert_eq!(coverage.complete_power_w, Some(0.0));
        assert_eq!(coverage.known_power_w, Some(0.0));
        assert_eq!(coverage.recorded_percent, Some(100.0));
    }
}

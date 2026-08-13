use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::config::EnergyMeterLinkConfig;

#[derive(Debug, Clone, Copy)]
pub(super) struct MeterReading {
    pub id: Uuid,
    pub power_w: f64,
    pub estimated_power_w: f64,
    pub energy_today_kwh: Option<f64>,
    pub available: bool,
    pub has_power_meter: bool,
}

#[derive(Debug, Default)]
pub(super) struct MeterTopology {
    pub contributions_w: HashMap<Uuid, f64>,
    pub parents: HashMap<Uuid, Uuid>,
    pub warnings: HashMap<Uuid, String>,
    pub home_power_w: f64,
    pub measured_power_w: f64,
    pub estimated_power_w: f64,
    pub energy_today_kwh: f64,
    pub energy_known: bool,
}

pub(super) fn resolve(
    readings: &[MeterReading],
    configured_links: &[EnergyMeterLinkConfig],
) -> MeterTopology {
    let readings = readings
        .iter()
        .map(|reading| (reading.id, *reading))
        .collect::<HashMap<_, _>>();
    let parents = valid_parents(&readings, configured_links);
    let children = child_index(&parents);
    let roots = readings
        .keys()
        .filter(|id| !parents.contains_key(id))
        .copied()
        .collect::<Vec<_>>();
    let mut resolved = MeterTopology {
        parents,
        ..MeterTopology::default()
    };
    for root in roots {
        resolve_root(root, &readings, &children, &mut resolved);
    }
    resolved
}

fn resolve_root(
    root: Uuid,
    readings: &HashMap<Uuid, MeterReading>,
    children: &HashMap<Uuid, Vec<Uuid>>,
    resolved: &mut MeterTopology,
) {
    let budget = effective_power(root, readings, children, &mut HashSet::new());
    resolved.home_power_w += budget;
    let source = source_power(root, readings, children, &mut HashSet::new());
    resolved.measured_power_w += source.0;
    resolved.estimated_power_w += source.1;
    allocate(
        root,
        budget,
        readings,
        children,
        &mut resolved.contributions_w,
        &mut resolved.warnings,
    );
    if let Some(energy) = source_energy(root, readings, children, &mut HashSet::new()) {
        resolved.energy_today_kwh += energy;
        resolved.energy_known = true;
    }
}

fn valid_parents(
    readings: &HashMap<Uuid, MeterReading>,
    links: &[EnergyMeterLinkConfig],
) -> HashMap<Uuid, Uuid> {
    links
        .iter()
        .filter(|link| {
            readings
                .get(&link.parent_device_id)
                .is_some_and(|reading| reading.has_power_meter)
                && readings
                    .get(&link.child_device_id)
                    .is_some_and(|reading| reading.has_power_meter)
        })
        .map(|link| (link.child_device_id, link.parent_device_id))
        .collect()
}

fn child_index(parents: &HashMap<Uuid, Uuid>) -> HashMap<Uuid, Vec<Uuid>> {
    let mut children = HashMap::<Uuid, Vec<Uuid>>::new();
    for (&child, &parent) in parents {
        children.entry(parent).or_default().push(child);
    }
    children
}

fn effective_power(
    id: Uuid,
    readings: &HashMap<Uuid, MeterReading>,
    children: &HashMap<Uuid, Vec<Uuid>>,
    visiting: &mut HashSet<Uuid>,
) -> f64 {
    if !visiting.insert(id) {
        return 0.0;
    }
    let reading = readings[&id];
    let child_total = children
        .get(&id)
        .into_iter()
        .flatten()
        .map(|child| effective_power(*child, readings, children, visiting))
        .sum::<f64>();
    visiting.remove(&id);
    if reading.available && (reading.has_power_meter || reading.estimated_power_w > 0.0) {
        reading.power_w.max(0.0)
    } else {
        child_total
    }
}

fn source_power(
    id: Uuid,
    readings: &HashMap<Uuid, MeterReading>,
    children: &HashMap<Uuid, Vec<Uuid>>,
    visiting: &mut HashSet<Uuid>,
) -> (f64, f64) {
    if !visiting.insert(id) {
        return (0.0, 0.0);
    }
    let reading = readings[&id];
    let result = if reading.available && reading.has_power_meter {
        (reading.power_w.max(0.0), 0.0)
    } else if reading.available && reading.estimated_power_w > 0.0 {
        (0.0, reading.power_w.max(0.0))
    } else {
        children
            .get(&id)
            .into_iter()
            .flatten()
            .map(|child| source_power(*child, readings, children, visiting))
            .fold((0.0, 0.0), |totals, value| {
                (totals.0 + value.0, totals.1 + value.1)
            })
    };
    visiting.remove(&id);
    result
}

fn source_energy(
    id: Uuid,
    readings: &HashMap<Uuid, MeterReading>,
    children: &HashMap<Uuid, Vec<Uuid>>,
    visiting: &mut HashSet<Uuid>,
) -> Option<f64> {
    if !visiting.insert(id) {
        return None;
    }
    let reading = readings[&id];
    let result = reading.energy_today_kwh.or_else(|| {
        let values = children
            .get(&id)
            .into_iter()
            .flatten()
            .filter_map(|child| source_energy(*child, readings, children, visiting))
            .collect::<Vec<_>>();
        (!values.is_empty()).then(|| values.into_iter().sum())
    });
    visiting.remove(&id);
    result
}

fn allocate(
    id: Uuid,
    budget: f64,
    readings: &HashMap<Uuid, MeterReading>,
    children: &HashMap<Uuid, Vec<Uuid>>,
    contributions: &mut HashMap<Uuid, f64>,
    warnings: &mut HashMap<Uuid, String>,
) {
    let Some(child_ids) = children.get(&id) else {
        contributions.insert(id, budget.max(0.0));
        return;
    };
    let child_powers = child_ids
        .iter()
        .map(|child| {
            (
                *child,
                effective_power(*child, readings, children, &mut HashSet::new()),
            )
        })
        .collect::<Vec<_>>();
    let children_total = child_powers.iter().map(|(_, power)| power).sum::<f64>();
    let scale = if children_total > budget && children_total > 0.0 {
        warnings.insert(
            id,
            "Downstream meters currently report more power than this parent; allocations were scaled to the parent total.".into(),
        );
        budget / children_total
    } else {
        1.0
    };
    contributions.insert(id, (budget - children_total).max(0.0));
    for (child, power) in child_powers {
        allocate(
            child,
            power * scale,
            readings,
            children,
            contributions,
            warnings,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(id: Uuid, power_w: f64) -> MeterReading {
        MeterReading {
            id,
            power_w,
            estimated_power_w: 0.0,
            energy_today_kwh: None,
            available: true,
            has_power_meter: true,
        }
    }

    #[test]
    fn parent_is_counted_once_and_children_explain_its_remainder() {
        let parent = Uuid::new_v4();
        let child = Uuid::new_v4();
        let topology = resolve(
            &[reading(parent, 100.0), reading(child, 40.0)],
            &[EnergyMeterLinkConfig {
                parent_device_id: parent,
                child_device_id: child,
            }],
        );
        assert_eq!(topology.home_power_w, 100.0);
        assert_eq!(topology.contributions_w[&parent], 60.0);
        assert_eq!(topology.contributions_w[&child], 40.0);
    }

    #[test]
    fn nested_meters_are_allocated_recursively_without_double_counting() {
        let root = Uuid::new_v4();
        let board = Uuid::new_v4();
        let plug = Uuid::new_v4();
        let topology = resolve(
            &[
                reading(root, 100.0),
                reading(board, 60.0),
                reading(plug, 20.0),
            ],
            &[
                EnergyMeterLinkConfig {
                    parent_device_id: root,
                    child_device_id: board,
                },
                EnergyMeterLinkConfig {
                    parent_device_id: board,
                    child_device_id: plug,
                },
            ],
        );
        assert_eq!(topology.home_power_w, 100.0);
        assert_eq!(topology.contributions_w[&root], 40.0);
        assert_eq!(topology.contributions_w[&board], 40.0);
        assert_eq!(topology.contributions_w[&plug], 20.0);
    }

    #[test]
    fn noisy_children_are_scaled_instead_of_creating_negative_remainders() {
        let parent = Uuid::new_v4();
        let first = Uuid::new_v4();
        let second = Uuid::new_v4();
        let topology = resolve(
            &[
                reading(parent, 30.0),
                reading(first, 40.0),
                reading(second, 20.0),
            ],
            &[
                EnergyMeterLinkConfig {
                    parent_device_id: parent,
                    child_device_id: first,
                },
                EnergyMeterLinkConfig {
                    parent_device_id: parent,
                    child_device_id: second,
                },
            ],
        );
        let allocated = topology.contributions_w.values().sum::<f64>();
        assert!((allocated - 30.0).abs() < 0.001);
        assert_eq!(topology.contributions_w[&parent], 0.0);
        assert!(topology.warnings.contains_key(&parent));
    }
}

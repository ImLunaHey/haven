use std::{collections::HashMap, time::Duration};

use chrono::{DateTime, Timelike, Utc};

use crate::{
    AppState,
    domain::CapabilityKind,
    energy::{build_energy_overview_with_poe, capability_number},
};

mod coverage;

pub(crate) async fn run(state: AppState) {
    loop {
        if let Err(error) = record(&state).await {
            tracing::warn!(%error, "energy sample persistence failed");
        }
        let seconds = state.config.load().energy.sample_interval_seconds;
        tokio::time::sleep(Duration::from_secs(seconds)).await;
    }
}

async fn record(state: &AppState) -> anyhow::Result<()> {
    let Some(pool) = &state.pool else {
        return Ok(());
    };
    let home = state.home.read().await.clone();
    let poe_loads = state.poe_loads.read().await.clone();
    let config = state.config.load().energy.clone();
    let overview = build_energy_overview_with_poe(&home, &poe_loads, &HashMap::new(), &config);
    let recorded_at = sample_timestamp(Utc::now(), config.sample_interval_seconds);
    let device_availability = sample_availability(&home, &poe_loads);
    let aggregate_coverage = coverage::scopes(&home, &poe_loads, &overview, &device_availability);
    let mut transaction = pool.begin().await?;

    upsert(
        &mut transaction,
        home.id,
        "home",
        recorded_at,
        PersistedSample {
            measured_power_w: aggregate_coverage.home.complete_power_w,
            known_power_w: aggregate_coverage.home.known_power_w,
            recorded_coverage_percent: aggregate_coverage.home.recorded_percent,
            estimated_power_w: None,
        },
    )
    .await?;
    for room in &home.rooms {
        let coverage =
            aggregate_coverage
                .rooms
                .get(&room.id)
                .copied()
                .unwrap_or(coverage::SampleCoverage {
                    complete_power_w: None,
                    known_power_w: None,
                    recorded_percent: None,
                });
        upsert(
            &mut transaction,
            room.id,
            "room",
            recorded_at,
            PersistedSample {
                measured_power_w: coverage.complete_power_w,
                known_power_w: coverage.known_power_w,
                recorded_coverage_percent: coverage.recorded_percent,
                estimated_power_w: None,
            },
        )
        .await?;
    }
    for device in &overview.devices {
        let availability = device_availability
            .get(&device.id)
            .copied()
            .unwrap_or_else(|| SampleAvailability {
                expected_measured: poe_loads.iter().any(|load| load.id == device.id),
                missing_measured: false,
            });
        upsert(
            &mut transaction,
            device.id,
            "device",
            recorded_at,
            PersistedSample {
                measured_power_w: availability
                    .complete_recording()
                    .then_some(device.measured_power_w),
                known_power_w: availability
                    .complete_recording()
                    .then_some(device.measured_power_w),
                recorded_coverage_percent: availability.expected_measured.then_some(
                    if availability.missing_measured {
                        0.0
                    } else {
                        100.0
                    },
                ),
                estimated_power_w: None,
            },
        )
        .await?;
    }
    for link in &config.meter_links {
        record_topology_baseline(
            &mut transaction,
            link.child_device_id,
            link.parent_device_id,
            recorded_at,
        )
        .await?;
    }
    transaction.commit().await?;
    Ok(())
}

async fn record_topology_baseline(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    child: uuid::Uuid,
    parent: uuid::Uuid,
    recorded_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO energy_meter_topology_history (child_device_id, parent_device_id, recorded_at) SELECT $1, $2, $3 WHERE (SELECT parent_device_id FROM energy_meter_topology_history WHERE child_device_id = $1 ORDER BY recorded_at DESC LIMIT 1) IS DISTINCT FROM $2")
        .bind(child).bind(parent).bind(recorded_at).execute(&mut **transaction).await?;
    Ok(())
}

#[derive(Clone, Copy)]
struct PersistedSample {
    measured_power_w: Option<f64>,
    known_power_w: Option<f64>,
    recorded_coverage_percent: Option<f64>,
    estimated_power_w: Option<f64>,
}

async fn upsert(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    scope_id: uuid::Uuid,
    scope_kind: &str,
    recorded_at: DateTime<Utc>,
    sample: PersistedSample,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO energy_samples (scope_id, scope_kind, recorded_at, measured_power_w, known_power_w, recorded_coverage_percent, estimated_power_w) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (scope_id, recorded_at) DO UPDATE SET measured_power_w = EXCLUDED.measured_power_w, known_power_w = EXCLUDED.known_power_w, recorded_coverage_percent = EXCLUDED.recorded_coverage_percent, estimated_power_w = EXCLUDED.estimated_power_w",
    )
    .bind(scope_id)
    .bind(scope_kind)
    .bind(recorded_at)
    .bind(sample.measured_power_w.map(|value| value.max(0.0)))
    .bind(sample.known_power_w.map(|value| value.max(0.0)))
    .bind(
        sample
            .recorded_coverage_percent
            .map(|value| value.clamp(0.0, 100.0)),
    )
    .bind(sample.estimated_power_w.map(|value| value.max(0.0)))
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SampleAvailability {
    expected_measured: bool,
    missing_measured: bool,
}

impl SampleAvailability {
    fn complete_recording(self) -> bool {
        self.expected_measured && !self.missing_measured
    }
}

fn sample_availability(
    home: &crate::domain::Home,
    poe_loads: &[crate::energy::PoeEnergyLoad],
) -> HashMap<uuid::Uuid, SampleAvailability> {
    let mut availability = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .map(|device| {
            let expected_measured = device
                .capabilities
                .iter()
                .any(|capability| capability.kind == CapabilityKind::Power);
            (
                device.id,
                SampleAvailability {
                    expected_measured,
                    missing_measured: expected_measured
                        && (!device.available
                            || capability_number(device, CapabilityKind::Power).is_none()),
                },
            )
        })
        .collect::<HashMap<_, _>>();
    availability.extend(poe_loads.iter().map(|load| {
        (
            load.id,
            SampleAvailability {
                expected_measured: true,
                missing_measured: false,
            },
        )
    }));
    availability
}

fn sample_timestamp(now: DateTime<Utc>, interval_seconds: u64) -> DateTime<Utc> {
    let interval = i64::try_from(interval_seconds).unwrap_or(300).max(1);
    let timestamp = now.timestamp().div_euclid(interval) * interval;
    DateTime::from_timestamp(timestamp, 0)
        .and_then(|value| value.with_nanosecond(0))
        .unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_share_a_stable_sampling_bucket() {
        let first = DateTime::parse_from_rfc3339("2026-08-11T10:02:01Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let second = first + chrono::Duration::seconds(120);

        assert_eq!(sample_timestamp(first, 300), sample_timestamp(second, 300));
        assert_eq!(sample_timestamp(first, 300).minute(), 0);
    }

    #[test]
    fn unavailable_power_meters_are_unknown_not_measured_zero() {
        let mut home = crate::seed::seed().0;
        let meter = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| {
                device
                    .capabilities
                    .iter()
                    .any(|capability| capability.kind == crate::domain::CapabilityKind::Power)
            })
            .expect("power meter");
        meter.available = false;
        let meter_id = meter.id;
        let availability = sample_availability(&home, &[]);

        assert_eq!(
            availability[&meter_id],
            SampleAvailability {
                expected_measured: true,
                missing_measured: true,
            }
        );
    }

    #[test]
    fn an_available_meter_can_record_a_real_zero() {
        let home = crate::seed::seed().0;
        let meter =
            home.rooms
                .iter()
                .flat_map(|room| &room.devices)
                .find(|device| {
                    device.available
                        && device.capabilities.iter().any(|capability| {
                            capability.kind == crate::domain::CapabilityKind::Power
                        })
                })
                .expect("available power meter");
        let availability = sample_availability(&home, &[]);

        assert_eq!(
            availability[&meter.id],
            SampleAvailability {
                expected_measured: true,
                missing_measured: false,
            }
        );
    }

    #[test]
    fn a_power_capability_without_a_numeric_observation_is_missing() {
        let mut home = crate::seed::seed().0;
        let meter = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| {
                device
                    .capabilities
                    .iter()
                    .any(|capability| capability.kind == CapabilityKind::Power)
            })
            .expect("power meter");
        let capability = meter
            .capabilities
            .iter_mut()
            .find(|capability| capability.kind == CapabilityKind::Power)
            .expect("power capability");
        capability.value = crate::domain::CapabilityValue::Text("unknown".into());
        let meter_id = meter.id;

        assert_eq!(
            sample_availability(&home, &[])[&meter_id],
            SampleAvailability {
                expected_measured: true,
                missing_measured: true,
            }
        );
    }
}

use std::collections::HashMap;

use axum::http::StatusCode;
use chrono::{DateTime, Duration, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::{
    EnergyMeterHistoryPoint, EnergyMeterPlacement, EnergyMeterSetupChange, EnergyMeterStatistics,
    EnergyMeterTopologyChange, RecordingMissingReason, RecordingState,
};
use crate::recording_continuity::RecordingContinuity;

type ApiError = (StatusCode, String);

pub(super) const QUERY_15_MINUTES: &str = "SELECT date_bin('15 minutes'::interval, recorded_at, TIMESTAMPTZ '1970-01-01') AS timestamp, avg(measured_power_w)::double precision AS measured_power_w, count(*)::bigint AS sample_count, count(measured_power_w)::bigint AS measured_count FROM energy_samples WHERE scope_id = $1 AND scope_kind = 'device' AND recorded_at >= $2 GROUP BY timestamp ORDER BY timestamp";
pub(super) const QUERY_HOURLY: &str = "SELECT date_trunc('hour', recorded_at) AS timestamp, avg(measured_power_w)::double precision AS measured_power_w, count(*)::bigint AS sample_count, count(measured_power_w)::bigint AS measured_count FROM energy_samples WHERE scope_id = $1 AND scope_kind = 'device' AND recorded_at >= $2 GROUP BY timestamp ORDER BY timestamp";
pub(super) const QUERY_FOUR_HOURS: &str = "SELECT date_bin('4 hours'::interval, recorded_at, TIMESTAMPTZ '1970-01-01') AS timestamp, avg(measured_power_w)::double precision AS measured_power_w, count(*)::bigint AS sample_count, count(measured_power_w)::bigint AS measured_count FROM energy_samples WHERE scope_id = $1 AND scope_kind = 'device' AND recorded_at >= $2 GROUP BY timestamp ORDER BY timestamp";

#[derive(Debug, Clone, FromRow)]
pub(super) struct StoredPoint {
    pub(super) timestamp: DateTime<Utc>,
    pub(super) measured_power_w: Option<f64>,
    pub(super) sample_count: i64,
    pub(super) measured_count: i64,
}

impl StoredPoint {
    pub(super) fn recorded_power_w(&self, expected_samples: i64) -> Option<f64> {
        (self.sample_count >= expected_samples && self.measured_count == self.sample_count)
            .then_some(self.measured_power_w)
            .flatten()
            .map(|value| value.max(0.0))
    }
}

#[derive(Clone, Copy)]
pub(super) struct StatisticsSpec {
    pub(super) minutes: u32,
    pub(super) expected_samples_per_bucket: i64,
    pub(super) expected_buckets: usize,
    pub(super) rate: f64,
}

pub(super) async fn load_points(
    pool: &PgPool,
    id: Uuid,
    cutoff: DateTime<Utc>,
    query: &str,
) -> Result<Vec<StoredPoint>, ApiError> {
    sqlx::query_as::<_, StoredPoint>(query)
        .bind(id)
        .bind(cutoff)
        .fetch_all(pool)
        .await
        .map_err(database_error)
}

pub(super) async fn load_last_recorded_at(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<DateTime<Utc>>, ApiError> {
    sqlx::query_scalar(
        "SELECT max(recorded_at) FROM energy_samples WHERE scope_id = $1 AND scope_kind = 'device' AND measured_power_w IS NOT NULL",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .map_err(database_error)
}

pub(super) fn points(
    stored: &[StoredPoint],
    device_id: Uuid,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    duration_minutes: u32,
    expected_samples: i64,
    continuity: &RecordingContinuity,
) -> Vec<EnergyMeterHistoryPoint> {
    let by_timestamp = stored
        .iter()
        .map(|point| (point.timestamp, point))
        .collect::<HashMap<_, _>>();
    let seconds = i64::from(duration_minutes) * 60;
    let mut timestamp =
        DateTime::from_timestamp(start.timestamp().div_euclid(seconds) * seconds, 0)
            .unwrap_or(start);
    let mut result = Vec::new();
    while timestamp <= end {
        let point = by_timestamp.get(&timestamp);
        let required_samples = if timestamp + Duration::minutes(i64::from(duration_minutes)) > end {
            1
        } else {
            expected_samples
        };
        let measured_power_w = point.and_then(|point| point.recorded_power_w(required_samples));
        let known_reason = measured_power_w
            .is_none()
            .then(|| {
                continuity.known_reason(
                    Some(device_id),
                    timestamp,
                    timestamp + Duration::minutes(i64::from(duration_minutes)),
                )
            })
            .flatten();
        let estimated_power_w = None;
        let recording_state = if measured_power_w.is_some() {
            RecordingState::Recorded
        } else {
            RecordingState::Missing
        };
        result.push(EnergyMeterHistoryPoint {
            timestamp,
            measured_power_w,
            estimated_power_w,
            duration_minutes,
            recording_state,
            missing_reason: (recording_state == RecordingState::Missing)
                .then(|| known_reason.unwrap_or(RecordingMissingReason::SourceUnavailable)),
        });
        timestamp += Duration::minutes(i64::from(duration_minutes));
    }
    result
}

pub(super) fn statistics(
    current: &[StoredPoint],
    previous: &[StoredPoint],
    spec: StatisticsSpec,
) -> EnergyMeterStatistics {
    let mut powers = recorded_powers(current, spec.expected_samples_per_bucket);
    powers.sort_by(f64::total_cmp);
    let average = (!powers.is_empty()).then(|| powers.iter().sum::<f64>() / powers.len() as f64);
    let energy = (!powers.is_empty()).then(|| energy_kwh(&powers, spec.minutes));
    let previous_powers = recorded_powers(previous, spec.expected_samples_per_bucket);
    let previous_energy =
        (!previous_powers.is_empty()).then(|| energy_kwh(&previous_powers, spec.minutes));
    let always_on = powers.get(powers.len().saturating_sub(1) / 10).copied();
    let complete_current = spec.expected_buckets > 0 && powers.len() >= spec.expected_buckets;
    let complete_previous =
        spec.expected_buckets > 0 && previous_powers.len() >= spec.expected_buckets;
    EnergyMeterStatistics {
        minimum_power_w: powers.first().copied(),
        average_power_w: average,
        peak_power_w: powers.last().copied(),
        always_on_power_w: always_on,
        energy_kwh: energy,
        previous_energy_kwh: previous_energy,
        change_percent: (complete_current && complete_previous)
            .then_some(previous_energy)
            .flatten()
            .filter(|value| *value > 0.0)
            .and_then(|value| energy.map(|energy| (energy - value) / value * 100.0)),
        usage_cost_minor: energy.map(|energy| energy * spec.rate),
        standby_cost_minor_per_month: always_on
            .map(|power| power * 24.0 * 30.0 / 1_000.0 * spec.rate),
        recorded_coverage_percent: if spec.expected_buckets == 0 {
            0.0
        } else {
            powers.len().min(spec.expected_buckets) as f64 / spec.expected_buckets as f64 * 100.0
        },
    }
}

fn recorded_powers(points: &[StoredPoint], expected_samples: i64) -> Vec<f64> {
    points
        .iter()
        .filter_map(|point| point.recorded_power_w(expected_samples))
        .collect()
}

fn energy_kwh(powers: &[f64], minutes: u32) -> f64 {
    powers.iter().sum::<f64>() * f64::from(minutes) / 60.0 / 1_000.0
}

pub(super) async fn topology_changes(
    pool: &PgPool,
    child: Uuid,
    names: &HashMap<Uuid, String>,
) -> Result<Vec<EnergyMeterTopologyChange>, ApiError> {
    let rows = sqlx::query_as::<_, (DateTime<Utc>, Option<Uuid>)>("SELECT recorded_at, parent_device_id FROM energy_meter_topology_history WHERE child_device_id = $1 ORDER BY recorded_at DESC LIMIT 20")
        .bind(child).fetch_all(pool).await.map_err(database_error)?;
    Ok(rows
        .into_iter()
        .map(
            |(recorded_at, parent_device_id)| EnergyMeterTopologyChange {
                recorded_at,
                parent_device_name: parent_device_id.and_then(|id| names.get(&id).cloned()),
                parent_device_id,
            },
        )
        .collect())
}

pub(super) async fn setup_changes(
    pool: &PgPool,
    device_id: Uuid,
    names: &HashMap<Uuid, String>,
) -> Result<Vec<EnergyMeterSetupChange>, ApiError> {
    let rows = sqlx::query_as::<_, (DateTime<Utc>, String, Option<String>, Option<Uuid>, String)>(
        "SELECT recorded_at, placement, label, parent_device_id, room_name FROM energy_meter_setup_history WHERE device_id = $1 ORDER BY recorded_at DESC LIMIT 20",
    )
    .bind(device_id)
    .fetch_all(pool)
    .await
    .map_err(database_error)?;
    Ok(rows
        .into_iter()
        .filter_map(
            |(recorded_at, placement, label, parent_device_id, room_name)| {
                parse_placement(&placement).map(|placement| EnergyMeterSetupChange {
                    recorded_at,
                    placement,
                    label,
                    parent_device_name: parent_device_id.and_then(|id| names.get(&id).cloned()),
                    parent_device_id,
                    room_name,
                })
            },
        )
        .collect())
}

fn parse_placement(value: &str) -> Option<EnergyMeterPlacement> {
    match value {
        "whole_home" => Some(EnergyMeterPlacement::WholeHome),
        "panel" => Some(EnergyMeterPlacement::Panel),
        "circuit" => Some(EnergyMeterPlacement::Circuit),
        "appliance" => Some(EnergyMeterPlacement::Appliance),
        _ => None,
    }
}

fn database_error(error: sqlx::Error) -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(power: f64) -> StoredPoint {
        StoredPoint {
            timestamp: DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
                .expect("timestamp")
                .with_timezone(&Utc),
            measured_power_w: Some(power),
            sample_count: 1,
            measured_count: 1,
        }
    }

    fn spec(
        minutes: u32,
        expected_samples_per_bucket: i64,
        expected_buckets: usize,
        rate: f64,
    ) -> StatisticsSpec {
        StatisticsSpec {
            minutes,
            expected_samples_per_bucket,
            expected_buckets,
            rate,
        }
    }

    #[test]
    fn statistics_integrate_only_recorded_buckets_and_compare_periods() {
        let stats = statistics(
            &[point(100.0), point(200.0)],
            &[point(100.0), point(100.0)],
            spec(60, 1, 2, 25.0),
        );
        assert_eq!(stats.energy_kwh, Some(0.3));
        assert_eq!(stats.previous_energy_kwh, Some(0.2));
        assert!((stats.change_percent.expect("change") - 50.0).abs() < 0.000_001);
        assert_eq!(stats.usage_cost_minor, Some(7.5));
    }

    #[test]
    fn sparse_history_remains_sparse() {
        let stored = point(42.0);
        let points = points(
            std::slice::from_ref(&stored),
            Uuid::nil(),
            stored.timestamp,
            stored.timestamp + Duration::minutes(30),
            15,
            1,
            &RecordingContinuity::default(),
        );
        assert_eq!(points.len(), 3);
        assert_eq!(points[0].measured_power_w, Some(42.0));
        assert_eq!(points[1].measured_power_w, None);
    }

    #[test]
    fn explicit_unknown_samples_do_not_become_zero_or_affect_statistics() {
        let recorded = point(42.0);
        let unknown = StoredPoint {
            timestamp: recorded.timestamp + Duration::minutes(15),
            measured_power_w: None,
            sample_count: 1,
            measured_count: 0,
        };
        let points = points(
            &[recorded.clone(), unknown.clone()],
            Uuid::nil(),
            recorded.timestamp,
            unknown.timestamp,
            15,
            1,
            &RecordingContinuity::default(),
        );
        let stats = statistics(&[recorded], &[unknown], spec(15, 1, 2, 25.0));

        assert_eq!(points[1].measured_power_w, None);
        assert_eq!(points[1].estimated_power_w, None);
        assert_eq!(stats.average_power_w, Some(42.0));
        assert_eq!(stats.previous_energy_kwh, None);
        assert_eq!(stats.recorded_coverage_percent, 50.0);
        assert_eq!(stats.change_percent, None);
    }

    #[test]
    fn historical_estimates_are_missing_and_never_enter_recorded_statistics() {
        let timestamp = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let missing = StoredPoint {
            timestamp,
            measured_power_w: None,
            sample_count: 1,
            measured_count: 0,
        };
        let history = points(
            std::slice::from_ref(&missing),
            Uuid::nil(),
            timestamp,
            timestamp,
            15,
            1,
            &RecordingContinuity::default(),
        );
        let stats = statistics(&[missing], &[], spec(15, 1, 1, 25.0));

        assert_eq!(history[0].recording_state, RecordingState::Missing);
        assert_eq!(history[0].estimated_power_w, None);
        assert_eq!(stats.average_power_w, None);
        assert_eq!(stats.energy_kwh, None);
        assert_eq!(stats.usage_cost_minor, None);
        assert!(!QUERY_15_MINUTES.contains("estimated_power_w"));
    }

    #[test]
    fn a_partially_observed_bucket_remains_missing() {
        let partial = StoredPoint {
            timestamp: DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
                .expect("timestamp")
                .with_timezone(&Utc),
            measured_power_w: Some(50.0),
            sample_count: 3,
            measured_count: 2,
        };

        assert_eq!(partial.recorded_power_w(3), None);
        assert_eq!(
            statistics(&[partial], &[], spec(15, 3, 1, 25.0),).energy_kwh,
            None
        );
    }

    #[test]
    fn the_open_bucket_uses_available_samples_without_relaxing_completed_buckets() {
        let start = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let mut completed = point(40.0);
        completed.sample_count = 2;
        completed.measured_count = 2;
        let mut open = point(50.0);
        open.timestamp = start + Duration::minutes(15);
        open.sample_count = 2;
        open.measured_count = 2;

        let history = points(
            &[completed, open],
            Uuid::nil(),
            start,
            start + Duration::minutes(20),
            15,
            3,
            &RecordingContinuity::default(),
        );

        assert_eq!(history[0].recording_state, RecordingState::Missing);
        assert_eq!(history[0].measured_power_w, None);
        assert_eq!(history[1].recording_state, RecordingState::Recorded);
        assert_eq!(history[1].measured_power_w, Some(50.0));
    }

    #[test]
    fn a_recorded_bucket_takes_precedence_over_a_brief_availability_flap() {
        let device_id = Uuid::new_v4();
        let recorded = point(50.0);
        let continuity = RecordingContinuity::with_offline(
            recorded.timestamp + Duration::minutes(1),
            recorded.timestamp + Duration::minutes(2),
        );

        let history = points(
            std::slice::from_ref(&recorded),
            device_id,
            recorded.timestamp,
            recorded.timestamp,
            15,
            1,
            &continuity,
        );
        let stats = statistics(&[recorded], &[], spec(15, 1, 1, 25.0));

        assert_eq!(history[0].recording_state, RecordingState::Recorded);
        assert_eq!(history[0].measured_power_w, Some(50.0));
        assert_eq!(history[0].missing_reason, None);
        assert_eq!(stats.average_power_w, Some(50.0));
        assert_eq!(stats.recorded_coverage_percent, 100.0);
    }
}

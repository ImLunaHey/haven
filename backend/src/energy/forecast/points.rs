use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::StoredEnergySample;
use crate::energy::forecast_profile::Prediction;
use crate::{
    domain::{EnergyForecastPoint, RecordingState},
    recording_continuity::RecordingContinuity,
};

mod history;

#[derive(Clone, Copy)]
pub(super) struct PointSpec {
    pub(super) horizon_hours: i64,
    pub(super) interval_hours: i64,
    pub(super) expected_samples_per_hour: i64,
}

#[derive(Default)]
struct PointValues {
    measured_power_w: Option<f64>,
    known_power_w: Option<f64>,
    recorded_coverage_percent: Option<f64>,
    estimated_power_w: Option<f64>,
    lower_power_w: Option<f64>,
    upper_power_w: Option<f64>,
}

pub(super) fn build(
    scope_id: Uuid,
    start: DateTime<Utc>,
    samples: &[StoredEnergySample],
    spec: PointSpec,
    prediction: &impl Fn(i64) -> Prediction,
    continuity: &RecordingContinuity,
) -> Vec<EnergyForecastPoint> {
    let half_horizon = spec.horizon_hours / 2;
    (-half_horizon + spec.interval_hours..=half_horizon)
        .step_by(spec.interval_hours as usize)
        .map(|offset| {
            let values = if offset <= 0 {
                history::values(scope_id, start, offset, samples, spec, continuity)
            } else {
                predicted_values(offset, spec.interval_hours, prediction)
            };
            EnergyForecastPoint {
                timestamp: start + Duration::hours(offset),
                power_w: values.measured_power_w.or(values.estimated_power_w),
                measured_power_w: values.measured_power_w,
                known_power_w: values.known_power_w,
                recorded_coverage_percent: values.recorded_coverage_percent,
                estimated_power_w: values.estimated_power_w,
                lower_power_w: values.lower_power_w,
                upper_power_w: values.upper_power_w,
                duration_hours: spec.interval_hours.try_into().unwrap_or(u32::MAX),
                recording_state: recording_state(values.measured_power_w, values.estimated_power_w),
                missing_reason: (values.measured_power_w.is_none()
                    && values.estimated_power_w.is_none())
                .then(|| {
                    if values
                        .recorded_coverage_percent
                        .is_some_and(|coverage| coverage < 100.0)
                    {
                        crate::domain::RecordingMissingReason::DeviceUnavailable
                    } else {
                        continuity.reason(
                            Some(scope_id),
                            start + Duration::hours(offset - spec.interval_hours + 1),
                            start + Duration::hours(offset + 1),
                        )
                    }
                }),
            }
        })
        .collect()
}

fn predicted_values(
    offset: i64,
    interval_hours: i64,
    prediction: &impl Fn(i64) -> Prediction,
) -> PointValues {
    let predictions = (offset - interval_hours + 1..=offset)
        .map(prediction)
        .collect::<Vec<_>>();
    let mean = predictions
        .iter()
        .map(|prediction| prediction.power_w)
        .sum::<f64>()
        / interval_hours as f64;
    let deviation = predictions
        .iter()
        .map(|prediction| prediction.deviation_w.powi(2))
        .sum::<f64>()
        .sqrt()
        / interval_hours as f64;
    PointValues {
        estimated_power_w: Some(mean),
        lower_power_w: Some((mean - deviation * 1.64).max(0.0)),
        upper_power_w: Some(mean + deviation * 1.64),
        ..PointValues::default()
    }
}

fn recording_state(measured: Option<f64>, estimated: Option<f64>) -> RecordingState {
    match (measured, estimated) {
        (Some(_), _) => RecordingState::Recorded,
        (None, Some(_)) => RecordingState::Estimated,
        (None, None) => RecordingState::Missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(scope_id: Uuid, timestamp: DateTime<Utc>, power_w: f64) -> StoredEnergySample {
        StoredEnergySample {
            scope_id,
            recorded_at: timestamp,
            measured_power_w: Some(power_w),
            known_power_w: Some(power_w),
            recorded_coverage_percent: Some(100.0),
            sample_count: 1,
            measured_count: 1,
            known_count: 1,
            coverage_count: 1,
        }
    }

    fn prediction(_: i64) -> Prediction {
        Prediction {
            power_w: 250.0,
            deviation_w: 25.0,
        }
    }

    #[test]
    fn estimates_only_the_future_half_of_each_horizon() {
        let start = DateTime::parse_from_rfc3339("2026-08-12T10:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);

        for (hours, interval) in [(24, 1), (7 * 24, 4), (30 * 24, 12)] {
            let points = build(
                Uuid::nil(),
                start,
                &[],
                PointSpec {
                    horizon_hours: hours,
                    interval_hours: interval,
                    expected_samples_per_hour: 1,
                },
                &prediction,
                &RecordingContinuity::default(),
            );
            let sampled_kwh = points
                .iter()
                .filter_map(|point| {
                    point
                        .estimated_power_w
                        .map(|power_w| power_w * f64::from(point.duration_hours))
                })
                .sum::<f64>()
                / 1_000.0;
            assert!((sampled_kwh - 250.0 * (hours / 2) as f64 / 1_000.0).abs() < 0.000_001);
        }
    }

    #[test]
    fn recorded_components_replace_only_the_hours_we_know() {
        let scope_id = Uuid::new_v4();
        let start = DateTime::parse_from_rfc3339("2026-08-12T10:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let samples = [StoredEnergySample {
            scope_id,
            recorded_at: start,
            measured_power_w: Some(80.0),
            known_power_w: Some(80.0),
            recorded_coverage_percent: Some(100.0),
            sample_count: 1,
            measured_count: 1,
            known_count: 1,
            coverage_count: 1,
        }];

        let points = build(
            scope_id,
            start,
            &samples,
            PointSpec {
                horizon_hours: 24,
                interval_hours: 1,
                expected_samples_per_hour: 1,
            },
            &prediction,
            &RecordingContinuity::default(),
        );
        let recorded = points
            .iter()
            .find(|point| point.timestamp == start)
            .expect("current recorded hour");

        assert_eq!(recorded.measured_power_w, Some(80.0));
        assert_eq!(recorded.estimated_power_w, None);
        assert_eq!(recorded.power_w, Some(80.0));
        assert!(
            points
                .iter()
                .filter(|point| point.timestamp < start)
                .all(|point| point.measured_power_w.is_none() && point.estimated_power_w.is_none())
        );
        assert!(
            points
                .iter()
                .filter(|point| point.timestamp > start)
                .all(|point| point.measured_power_w.is_none()
                    && point.estimated_power_w == Some(250.0))
        );
        assert!(
            points
                .iter()
                .filter(|point| point.timestamp > start)
                .all(|point| { point.lower_power_w.is_some() && point.upper_power_w.is_some() })
        );
    }

    #[test]
    fn unknown_and_partial_historical_intervals_remain_null() {
        let scope_id = Uuid::new_v4();
        let start = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let samples = [
            sample(scope_id, start - Duration::hours(3), 60.0),
            StoredEnergySample {
                scope_id,
                recorded_at: start - Duration::hours(2),
                measured_power_w: None,
                known_power_w: None,
                recorded_coverage_percent: None,
                sample_count: 1,
                measured_count: 0,
                known_count: 0,
                coverage_count: 0,
            },
            sample(scope_id, start - Duration::hours(1), 80.0),
            sample(scope_id, start, 90.0),
        ];
        let points = build(
            scope_id,
            start,
            &samples,
            PointSpec {
                horizon_hours: 24,
                interval_hours: 4,
                expected_samples_per_hour: 1,
            },
            &|_| Prediction {
                power_w: 100.0,
                deviation_w: 10.0,
            },
            &RecordingContinuity::default(),
        );
        let historical = points
            .iter()
            .find(|point| point.timestamp == start)
            .expect("historical interval");

        assert_eq!(historical.power_w, None);
        assert_eq!(historical.measured_power_w, None);
        assert_eq!(historical.estimated_power_w, None);
    }

    #[test]
    fn partial_aggregate_keeps_the_known_recorded_load_without_claiming_a_total() {
        let scope_id = Uuid::new_v4();
        let start = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let samples = [StoredEnergySample {
            scope_id,
            recorded_at: start,
            measured_power_w: None,
            known_power_w: Some(42.0),
            recorded_coverage_percent: Some(50.0),
            sample_count: 1,
            measured_count: 0,
            known_count: 1,
            coverage_count: 1,
        }];

        let point = build(
            scope_id,
            start,
            &samples,
            PointSpec {
                horizon_hours: 24,
                interval_hours: 1,
                expected_samples_per_hour: 1,
            },
            &prediction,
            &RecordingContinuity::default(),
        )
        .into_iter()
        .find(|point| point.timestamp == start)
        .expect("current hour");

        assert_eq!(point.power_w, None);
        assert_eq!(point.measured_power_w, None);
        assert_eq!(point.known_power_w, Some(42.0));
        assert_eq!(point.recorded_coverage_percent, Some(50.0));
        assert_eq!(point.recording_state, RecordingState::Missing);
        assert_eq!(
            point.missing_reason,
            Some(crate::domain::RecordingMissingReason::DeviceUnavailable)
        );
    }

    #[test]
    fn current_hour_uses_available_samples_without_relaxing_completed_hours() {
        let scope_id = Uuid::new_v4();
        let start = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let samples = [
            StoredEnergySample {
                scope_id,
                recorded_at: start - Duration::hours(1),
                measured_power_w: Some(70.0),
                known_power_w: Some(70.0),
                recorded_coverage_percent: Some(100.0),
                sample_count: 6,
                measured_count: 6,
                known_count: 6,
                coverage_count: 6,
            },
            StoredEnergySample {
                scope_id,
                recorded_at: start,
                measured_power_w: Some(80.0),
                known_power_w: Some(80.0),
                recorded_coverage_percent: Some(100.0),
                sample_count: 6,
                measured_count: 6,
                known_count: 6,
                coverage_count: 6,
            },
        ];

        let points = build(
            scope_id,
            start,
            &samples,
            PointSpec {
                horizon_hours: 24,
                interval_hours: 1,
                expected_samples_per_hour: 12,
            },
            &prediction,
            &RecordingContinuity::default(),
        );

        let previous = points
            .iter()
            .find(|point| point.timestamp == start - Duration::hours(1))
            .expect("previous hour");
        let current = points
            .iter()
            .find(|point| point.timestamp == start)
            .expect("current hour");

        assert_eq!(previous.measured_power_w, None);
        assert_eq!(previous.known_power_w, None);
        assert_eq!(current.measured_power_w, Some(80.0));
        assert_eq!(current.known_power_w, Some(80.0));
        assert_eq!(current.recording_state, RecordingState::Recorded);
    }

    #[test]
    fn a_known_outage_overrides_an_aggregated_historical_value() {
        let scope_id = Uuid::new_v4();
        let start = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let samples = [sample(scope_id, start, 80.0)];
        let continuity = RecordingContinuity::with_offline(
            start + Duration::minutes(10),
            start + Duration::minutes(20),
        );

        let points = build(
            scope_id,
            start,
            &samples,
            PointSpec {
                horizon_hours: 24,
                interval_hours: 1,
                expected_samples_per_hour: 1,
            },
            &prediction,
            &continuity,
        );
        let point = points
            .iter()
            .find(|point| point.timestamp == start)
            .expect("current hour");

        assert_eq!(point.measured_power_w, None);
        assert_eq!(point.recording_state, RecordingState::Missing);
        assert_eq!(
            point.missing_reason,
            Some(crate::domain::RecordingMissingReason::HavenOffline)
        );
    }
}

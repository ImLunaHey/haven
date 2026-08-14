use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::super::StoredEnergySample;
use super::{PointSpec, PointValues};
use crate::recording_continuity::RecordingContinuity;

pub(super) fn values(
    scope_id: Uuid,
    start: DateTime<Utc>,
    offset: i64,
    samples: &[StoredEnergySample],
    spec: PointSpec,
    continuity: &RecordingContinuity,
) -> PointValues {
    let recordings = (offset - spec.interval_hours + 1..=offset)
        .map(|hour_offset| {
            let timestamp = start + Duration::hours(hour_offset);
            continuity
                .known_reason(Some(scope_id), timestamp, timestamp + Duration::hours(1))
                .is_none()
                .then(|| recorded_sample(samples, timestamp))
                .flatten()
        })
        .collect::<Vec<_>>();
    PointValues {
        measured_power_w: average_observations(&recordings, |sample| {
            sample.recorded_power_w(required_samples(
                sample,
                start,
                spec.expected_samples_per_hour,
            ))
        }),
        known_power_w: average_observations(&recordings, |sample| {
            sample.known_power_w(required_samples(
                sample,
                start,
                spec.expected_samples_per_hour,
            ))
        }),
        recorded_coverage_percent: average_observations(&recordings, |sample| {
            sample.recorded_coverage_percent(required_samples(
                sample,
                start,
                spec.expected_samples_per_hour,
            ))
        }),
        ..PointValues::default()
    }
}

fn required_samples(
    sample: &StoredEnergySample,
    current_hour: DateTime<Utc>,
    expected_samples_per_hour: i64,
) -> i64 {
    if sample.recorded_at == current_hour {
        1
    } else {
        expected_samples_per_hour
    }
}

fn average_observations(
    samples: &[Option<&StoredEnergySample>],
    value: impl Fn(&StoredEnergySample) -> Option<f64>,
) -> Option<f64> {
    let values = samples
        .iter()
        .map(|sample| sample.and_then(&value))
        .collect::<Option<Vec<_>>>()?;
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn recorded_sample(
    samples: &[StoredEnergySample],
    timestamp: DateTime<Utc>,
) -> Option<&StoredEnergySample> {
    samples
        .binary_search_by_key(&timestamp, |sample| sample.recorded_at)
        .ok()
        .map(|index| &samples[index])
}

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::{HistoryPoint, HistoryResponsePoint};
use crate::{
    AppState,
    domain::{CapabilityKind, CapabilityStateClass, RecordingMissingReason, RecordingState},
    recording_continuity::RecordingContinuity,
};

#[derive(Clone, Copy)]
pub(super) struct CapabilityRecording {
    device_id: Uuid,
    total_increasing: bool,
    holds_last_value: bool,
}

pub(super) async fn metadata(state: &AppState) -> HashMap<Uuid, CapabilityRecording> {
    state
        .home
        .read()
        .await
        .devices()
        .flat_map(|device| {
            device.capabilities.iter().map(|capability| {
                (
                    capability.id,
                    CapabilityRecording {
                        device_id: device.id,
                        total_increasing: capability.state_class
                            == Some(CapabilityStateClass::TotalIncreasing),
                        holds_last_value: matches!(
                            capability.kind,
                            CapabilityKind::Battery | CapabilityKind::Illuminance
                        ),
                    },
                )
            })
        })
        .collect()
}

pub(super) fn annotate(
    points: &[HistoryPoint],
    bucket_seconds: i64,
    now: DateTime<Utc>,
    metadata: &HashMap<Uuid, CapabilityRecording>,
    continuity: &RecordingContinuity,
) -> Vec<HistoryResponsePoint> {
    let mut grouped = HashMap::<Uuid, Vec<&HistoryPoint>>::new();
    for point in points {
        grouped.entry(point.capability_id).or_default().push(point);
    }
    let gap_threshold = Duration::seconds(bucket_seconds.saturating_mul(3));
    let mut result = Vec::new();
    for (capability_id, mut points) in grouped {
        points.sort_by_key(|point| point.timestamp);
        for (index, point) in points.iter().enumerate() {
            result.push(recorded(point));
            let Some(next) = points.get(index + 1) else {
                continue;
            };
            if next.timestamp - point.timestamp <= gap_threshold {
                continue;
            }
            let metadata = metadata.get(&capability_id);
            let known_reason = continuity.known_reason(
                metadata.map(|metadata| metadata.device_id),
                point.timestamp,
                next.timestamp,
            );
            if metadata.is_some_and(|metadata| metadata.holds_last_value) && known_reason.is_none()
            {
                continue;
            }
            result.push(gap(
                point,
                Some(next),
                next.timestamp,
                metadata,
                known_reason.unwrap_or(RecordingMissingReason::SourceUnavailable),
            ));
        }
        if let Some(last) = points.last()
            && now - last.timestamp > gap_threshold
        {
            let metadata = metadata.get(&capability_id);
            let known_reason = continuity.known_reason(
                metadata.map(|metadata| metadata.device_id),
                last.timestamp,
                now,
            );
            if metadata.is_some_and(|metadata| metadata.holds_last_value) && known_reason.is_none()
            {
                continue;
            }
            result.push(gap(
                last,
                None,
                now,
                metadata,
                known_reason.unwrap_or(RecordingMissingReason::SourceUnavailable),
            ));
        }
    }
    result.sort_by_key(|point| (point.timestamp, point.capability_id));
    result
}

fn recorded(point: &HistoryPoint) -> HistoryResponsePoint {
    HistoryResponsePoint {
        capability_id: point.capability_id,
        timestamp: point.timestamp,
        value: Some(point.value),
        recording_state: RecordingState::Recorded,
        missing_reason: None,
        recovered_change: None,
    }
}

fn gap(
    previous: &HistoryPoint,
    next: Option<&&HistoryPoint>,
    end: DateTime<Utc>,
    metadata: Option<&CapabilityRecording>,
    missing_reason: RecordingMissingReason,
) -> HistoryResponsePoint {
    let timestamp = previous.timestamp + (end - previous.timestamp) / 2;
    let recovered = next.and_then(|next| {
        metadata
            .is_some_and(|metadata| metadata.total_increasing)
            .then_some(next)
            .filter(|next| next.value >= previous.value)
    });
    HistoryResponsePoint {
        capability_id: previous.capability_id,
        timestamp,
        value: None,
        recording_state: if recovered.is_some() {
            RecordingState::Reconstructed
        } else {
            RecordingState::Missing
        },
        missing_reason: Some(missing_reason),
        recovered_change: recovered.map(|next| next.value - previous.value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recording_metadata(
        capability_id: Uuid,
        holds_last_value: bool,
    ) -> HashMap<Uuid, CapabilityRecording> {
        HashMap::from([(
            capability_id,
            CapabilityRecording {
                device_id: Uuid::new_v4(),
                total_increasing: false,
                holds_last_value,
            },
        )])
    }

    #[test]
    fn a_real_zero_remains_a_recorded_value() {
        let capability_id = Uuid::new_v4();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let result = annotate(
            &[HistoryPoint {
                capability_id,
                timestamp: now,
                value: 0.0,
            }],
            300,
            now,
            &HashMap::new(),
            &RecordingContinuity::default(),
        );

        assert_eq!(result[0].value, Some(0.0));
        assert_eq!(result[0].recording_state, RecordingState::Recorded);
        assert_eq!(result[0].missing_reason, None);
    }

    #[test]
    fn a_sparse_measurement_gets_a_typed_missing_marker() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 20.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::hours(1),
                value: 21.0,
            },
        ];
        let metadata = recording_metadata(capability_id, false);

        let result = annotate(
            &points,
            300,
            points[1].timestamp,
            &metadata,
            &RecordingContinuity::default(),
        );

        assert_eq!(result.len(), 3);
        assert_eq!(result[1].value, None);
        assert_eq!(result[1].recording_state, RecordingState::Missing);
        assert_eq!(
            result[1].missing_reason,
            Some(RecordingMissingReason::SourceUnavailable)
        );
    }

    #[test]
    fn a_cumulative_counter_recovers_the_exact_change_across_a_gap() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 10.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::hours(1),
                value: 10.6,
            },
        ];
        let metadata = HashMap::from([(
            capability_id,
            CapabilityRecording {
                device_id: Uuid::new_v4(),
                total_increasing: true,
                holds_last_value: false,
            },
        )]);

        let result = annotate(
            &points,
            300,
            points[1].timestamp,
            &metadata,
            &RecordingContinuity::default(),
        );

        assert_eq!(result[1].recording_state, RecordingState::Reconstructed);
        assert_eq!(result[1].value, None);
        assert!((result[1].recovered_change.expect("change") - 0.6).abs() < 0.000_001);
    }

    #[test]
    fn a_change_driven_reading_holds_its_value_between_reports() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 3.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::hours(1),
                value: 6.0,
            },
        ];
        let metadata = recording_metadata(capability_id, true);

        let result = annotate(
            &points,
            300,
            points[1].timestamp + Duration::hours(1),
            &metadata,
            &RecordingContinuity::default(),
        );

        assert_eq!(result.len(), 2);
        assert!(
            result
                .iter()
                .all(|point| point.recording_state == RecordingState::Recorded)
        );
    }

    #[test]
    fn a_known_outage_still_breaks_a_change_driven_reading() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 3.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::hours(1),
                value: 6.0,
            },
        ];
        let metadata = recording_metadata(capability_id, true);
        let continuity = RecordingContinuity::with_offline(
            start + Duration::minutes(10),
            start + Duration::minutes(50),
        );

        let result = annotate(&points, 300, points[1].timestamp, &metadata, &continuity);

        assert_eq!(result.len(), 3);
        assert_eq!(result[1].recording_state, RecordingState::Missing);
        assert_eq!(
            result[1].missing_reason,
            Some(RecordingMissingReason::HavenOffline)
        );
    }

    #[test]
    fn a_brief_availability_flap_does_not_invent_a_missing_bucket() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 20.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::minutes(10),
                value: 21.0,
            },
        ];
        let continuity = RecordingContinuity::with_offline(
            start + Duration::minutes(2),
            start + Duration::minutes(8),
        );

        let result = annotate(
            &points,
            300,
            points[1].timestamp,
            &HashMap::new(),
            &continuity,
        );

        assert_eq!(result.len(), 2);
        assert!(
            result
                .iter()
                .all(|point| point.recording_state == RecordingState::Recorded)
        );
    }

    #[test]
    fn a_long_known_outage_breaks_the_line_and_keeps_its_reason() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 20.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::minutes(20),
                value: 21.0,
            },
        ];
        let continuity = RecordingContinuity::with_offline(
            start + Duration::minutes(2),
            start + Duration::minutes(18),
        );

        let result = annotate(
            &points,
            300,
            points[1].timestamp,
            &HashMap::new(),
            &continuity,
        );

        assert_eq!(result.len(), 3);
        assert_eq!(result[1].recording_state, RecordingState::Missing);
        assert_eq!(
            result[1].missing_reason,
            Some(RecordingMissingReason::HavenOffline)
        );
    }

    #[test]
    fn a_new_open_outage_waits_until_a_recording_bucket_is_actually_missing() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let continuity = RecordingContinuity::with_offline(
            start + Duration::seconds(30),
            start + Duration::minutes(10),
        );

        let result = annotate(
            &[HistoryPoint {
                capability_id,
                timestamp: start,
                value: 20.0,
            }],
            300,
            start + Duration::minutes(10),
            &HashMap::new(),
            &continuity,
        );

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].recording_state, RecordingState::Recorded);
    }
}

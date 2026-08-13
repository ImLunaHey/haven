use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Duration, NaiveTime, Utc};
use uuid::Uuid;

use crate::{
    AppState,
    domain::{CapabilityKind, Home},
    history::HistoryPoint,
    recording_continuity::{self, RecordingContinuity},
};

pub(crate) async fn totals(state: &AppState, home: &Home) -> HashMap<Uuid, f64> {
    let capability_ids = energy_capability_ids(home);
    if capability_ids.is_empty() {
        return HashMap::new();
    }
    let start = start_of_today();
    let end = Utc::now();
    let continuity = recording_continuity::load(state.pool.as_ref(), start, end).await;
    let device_ids = energy_capability_device_ids(home);
    if let Some(pool) = &state.pool {
        let result = sqlx::query_as::<_, HistoryPoint>(
            "SELECT capability_id, recorded_at AS timestamp, value FROM sensor_history WHERE capability_id = ANY($1::uuid[]) AND recorded_at >= $2 UNION ALL (SELECT DISTINCT ON (capability_id) capability_id, recorded_at AS timestamp, value FROM sensor_history WHERE capability_id = ANY($1::uuid[]) AND recorded_at < $2 ORDER BY capability_id, recorded_at DESC) ORDER BY timestamp",
        )
        .bind(&capability_ids)
        .bind(start)
        .fetch_all(pool)
        .await;
        match result {
            Ok(rows) => {
                return totals_from_points_with_continuity(
                    &rows,
                    &capability_ids,
                    &device_ids,
                    start,
                    &continuity,
                );
            }
            Err(error) => {
                tracing::warn!(%error, "database daily energy query failed; using memory window")
            }
        }
    }
    let points = state
        .history
        .read()
        .await
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    totals_from_points_with_continuity(&points, &capability_ids, &device_ids, start, &continuity)
}

fn energy_capability_ids(home: &Home) -> Vec<Uuid> {
    home.rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| &device.capabilities)
        .filter(|capability| capability.kind == CapabilityKind::Energy)
        .map(|capability| capability.id)
        .collect()
}

fn energy_capability_device_ids(home: &Home) -> HashMap<Uuid, Uuid> {
    home.rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| {
            device
                .capabilities
                .iter()
                .filter(|capability| capability.kind == CapabilityKind::Energy)
                .map(|capability| (capability.id, device.id))
        })
        .collect()
}

fn start_of_today() -> DateTime<Utc> {
    Utc::now().date_naive().and_time(NaiveTime::MIN).and_utc()
}

#[cfg(test)]
fn totals_from_points(
    points: &[HistoryPoint],
    capability_ids: &[Uuid],
    start: DateTime<Utc>,
) -> HashMap<Uuid, f64> {
    totals_from_points_with_continuity(
        points,
        capability_ids,
        &HashMap::new(),
        start,
        &RecordingContinuity::default(),
    )
}

fn totals_from_points_with_continuity(
    points: &[HistoryPoint],
    capability_ids: &[Uuid],
    device_ids: &HashMap<Uuid, Uuid>,
    start: DateTime<Utc>,
    continuity: &RecordingContinuity,
) -> HashMap<Uuid, f64> {
    let selected = capability_ids.iter().copied().collect::<HashSet<_>>();
    let mut grouped = HashMap::<Uuid, Vec<&HistoryPoint>>::new();
    for point in points {
        if selected.contains(&point.capability_id) {
            grouped.entry(point.capability_id).or_default().push(point);
        }
    }
    grouped
        .into_iter()
        .filter_map(|(capability_id, mut points)| {
            points.sort_by_key(|point| point.timestamp);
            let mut intervals = points
                .windows(2)
                .map(|pair| pair[1].timestamp - pair[0].timestamp)
                .filter(|interval| *interval > Duration::zero())
                .collect::<Vec<_>>();
            intervals.sort();
            let threshold = if intervals.len() >= 2 {
                (intervals[(intervals.len() - 1) / 2] * 3).max(Duration::minutes(15))
            } else {
                Duration::minutes(15)
            };
            let changes = points.windows(2).filter(|pair| {
                pair[1].timestamp >= start
                    && pair[1].timestamp - pair[0].timestamp <= threshold
                    && continuity
                        .known_reason(
                            device_ids.get(&capability_id).copied(),
                            pair[0].timestamp,
                            pair[1].timestamp,
                        )
                        .is_none()
            });
            let mut recorded_changes = 0usize;
            let value = changes
                .map(|pair| {
                    recorded_changes += 1;
                    let previous = pair[0].value;
                    let current = pair[1].value;
                    if current >= previous {
                        current - previous
                    } else {
                        current.max(0.0)
                    }
                })
                .sum::<f64>();
            (recorded_changes > 0).then_some((capability_id, value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Days, Duration};

    #[test]
    fn sums_positive_counter_deltas_and_recovers_after_a_reset() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("time");
        let point = |minutes: i64, value: f64| HistoryPoint {
            capability_id,
            timestamp: start + Duration::minutes(minutes),
            value,
        };
        let points = [
            point(-5, 10.0),
            point(5, 10.4),
            point(10, 0.1),
            point(20, 0.3),
        ];
        let totals = totals_from_points(&points, &[capability_id], start);
        assert!(
            totals
                .get(&capability_id)
                .is_some_and(|value| (value - 0.7).abs() < 0.000_001)
        );
    }

    #[test]
    fn ignores_unselected_and_pre_window_changes() {
        let capability_id = Uuid::new_v4();
        let other = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("time");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start.checked_sub_days(Days::new(2)).expect("time"),
                value: 1.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start.checked_sub_days(Days::new(1)).expect("time"),
                value: 2.0,
            },
            HistoryPoint {
                capability_id: other,
                timestamp: start + chrono::Duration::minutes(1),
                value: 99.0,
            },
        ];
        assert!(totals_from_points(&points, &[capability_id], start).is_empty());
    }

    #[test]
    fn excludes_unknown_counter_periods_instead_of_treating_them_as_zero() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("time");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 10.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::hours(2),
                value: 11.0,
            },
        ];

        assert!(totals_from_points(&points, &[capability_id], start).is_empty());
    }

    #[test]
    fn preserves_a_genuine_zero_total_when_zero_was_recorded_twice() {
        let capability_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("time");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 0.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::minutes(5),
                value: 0.0,
            },
        ];

        assert_eq!(
            totals_from_points(&points, &[capability_id], start)[&capability_id],
            0.0
        );
    }

    #[test]
    fn excludes_a_proven_cumulative_change_across_an_outage_from_recorded_totals() {
        let capability_id = Uuid::new_v4();
        let device_id = Uuid::new_v4();
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("time");
        let points = [
            HistoryPoint {
                capability_id,
                timestamp: start,
                value: 10.0,
            },
            HistoryPoint {
                capability_id,
                timestamp: start + Duration::minutes(5),
                value: 10.2,
            },
        ];
        let continuity = RecordingContinuity::with_offline(
            start + Duration::minutes(1),
            start + Duration::minutes(2),
        );

        assert!(
            totals_from_points_with_continuity(
                &points,
                &[capability_id],
                &HashMap::from([(capability_id, device_id)]),
                start,
                &continuity,
            )
            .is_empty()
        );
    }
}

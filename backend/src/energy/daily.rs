use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveTime, Utc};
use uuid::Uuid;

use crate::{
    AppState,
    domain::{CapabilityKind, Home},
    history::HistoryPoint,
};

#[derive(sqlx::FromRow)]
struct DailyTotal {
    capability_id: Uuid,
    value: f64,
}

pub(crate) async fn totals(state: &AppState, home: &Home) -> HashMap<Uuid, f64> {
    let capability_ids = energy_capability_ids(home);
    if capability_ids.is_empty() {
        return HashMap::new();
    }
    let start = start_of_today();
    if let Some(pool) = &state.pool {
        let result = sqlx::query_as::<_, DailyTotal>(
            "WITH samples AS (SELECT capability_id, recorded_at, value FROM sensor_history WHERE capability_id = ANY($1::uuid[]) AND recorded_at >= $2 UNION ALL (SELECT DISTINCT ON (capability_id) capability_id, recorded_at, value FROM sensor_history WHERE capability_id = ANY($1::uuid[]) AND recorded_at < $2 ORDER BY capability_id, recorded_at DESC)), changes AS (SELECT capability_id, recorded_at, value, lag(value) OVER (PARTITION BY capability_id ORDER BY recorded_at) AS previous FROM samples) SELECT capability_id, COALESCE(sum(CASE WHEN previous IS NULL THEN 0 WHEN value >= previous THEN value - previous ELSE value END), 0)::double precision AS value FROM changes WHERE recorded_at >= $2 GROUP BY capability_id",
        )
        .bind(&capability_ids)
        .bind(start)
        .fetch_all(pool)
        .await;
        match result {
            Ok(rows) => {
                return rows
                    .into_iter()
                    .map(|row| (row.capability_id, row.value.max(0.0)))
                    .collect();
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
    totals_from_points(&points, &capability_ids, start)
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

fn start_of_today() -> DateTime<Utc> {
    Utc::now().date_naive().and_time(NaiveTime::MIN).and_utc()
}

fn totals_from_points(
    points: &[HistoryPoint],
    capability_ids: &[Uuid],
    start: DateTime<Utc>,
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
            let value = points
                .windows(2)
                .filter(|pair| pair[1].timestamp >= start)
                .map(|pair| {
                    let previous = pair[0].value;
                    let current = pair[1].value;
                    if current >= previous {
                        current - previous
                    } else {
                        current.max(0.0)
                    }
                })
                .sum::<f64>();
            (points.iter().any(|point| point.timestamp >= start)).then_some((capability_id, value))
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
}

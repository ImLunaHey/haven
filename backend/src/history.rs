use std::collections::BTreeMap;

use axum::{
    Json,
    extract::{Query, State},
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;

#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
pub(crate) struct HistoryPoint {
    pub(crate) capability_id: Uuid,
    pub(crate) timestamp: DateTime<Utc>,
    pub(crate) value: f64,
}

#[derive(Deserialize)]
pub(crate) struct HistoryQuery {
    capability_id: Option<Uuid>,
    range: Option<String>,
}

pub(crate) async fn get_history(
    State(state): State<AppState>,
    Query(query): Query<HistoryQuery>,
) -> Json<Vec<HistoryPoint>> {
    let (duration, bucket_seconds) = history_range(query.range.as_deref());
    let cutoff = Utc::now() - duration;
    if let Some(pool) = &state.pool {
        let result = sqlx::query_as::<_, HistoryPoint>(
            "SELECT capability_id, to_timestamp(floor(extract(epoch from recorded_at) / $3) * $3) AS timestamp, avg(value)::double precision AS value FROM sensor_history WHERE recorded_at >= $2 AND ($1::uuid IS NULL OR capability_id = $1) GROUP BY capability_id, floor(extract(epoch from recorded_at) / $3) ORDER BY timestamp",
        )
        .bind(query.capability_id)
        .bind(cutoff)
        .bind(bucket_seconds as f64)
        .fetch_all(pool)
        .await;
        match result {
            Ok(points) => return Json(points),
            Err(error) => {
                tracing::warn!(%error, "database history query failed; using memory window")
            }
        }
    }
    let points = state
        .history
        .read()
        .await
        .iter()
        .filter(|point| {
            point.timestamp >= cutoff
                && query
                    .capability_id
                    .is_none_or(|id| id == point.capability_id)
        })
        .cloned()
        .collect::<Vec<_>>();
    Json(downsample_history(&points, bucket_seconds))
}

pub(crate) fn history_range(range: Option<&str>) -> (Duration, i64) {
    match range {
        Some("7d") => (Duration::days(7), 30 * 60),
        Some("30d") => (Duration::days(30), 2 * 60 * 60),
        Some("12m") => (Duration::days(365), 24 * 60 * 60),
        _ => (Duration::hours(24), 5 * 60),
    }
}

pub(crate) fn downsample_history(
    points: &[HistoryPoint],
    bucket_seconds: i64,
) -> Vec<HistoryPoint> {
    let mut buckets = BTreeMap::<(Uuid, i64), (f64, usize)>::new();
    for point in points {
        let bucket = point.timestamp.timestamp().div_euclid(bucket_seconds) * bucket_seconds;
        let entry = buckets
            .entry((point.capability_id, bucket))
            .or_insert((0.0, 0));
        entry.0 += point.value;
        entry.1 += 1;
    }
    buckets
        .into_iter()
        .filter_map(|((capability_id, timestamp), (sum, count))| {
            DateTime::from_timestamp(timestamp, 0).map(|timestamp| HistoryPoint {
                capability_id,
                timestamp,
                value: sum / count as f64,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_use_bounded_aggregation_buckets() {
        assert_eq!(history_range(Some("24h")).1, 300);
        assert_eq!(history_range(Some("7d")).1, 1_800);
        assert_eq!(history_range(Some("30d")).1, 7_200);
        assert_eq!(history_range(Some("12m")).1, 86_400);
    }

    #[test]
    fn downsampling_averages_each_capability_separately() {
        let first = Uuid::new_v4();
        let second = Uuid::new_v4();
        let timestamp = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
        let points = [
            HistoryPoint {
                capability_id: first,
                timestamp,
                value: 10.0,
            },
            HistoryPoint {
                capability_id: first,
                timestamp,
                value: 20.0,
            },
            HistoryPoint {
                capability_id: second,
                timestamp,
                value: 40.0,
            },
        ];
        let result = downsample_history(&points, 300);
        assert_eq!(result.len(), 2);
        assert_eq!(
            result
                .iter()
                .find(|point| point.capability_id == first)
                .unwrap()
                .value,
            15.0
        );
        assert_eq!(
            result
                .iter()
                .find(|point| point.capability_id == second)
                .unwrap()
                .value,
            40.0
        );
    }
}

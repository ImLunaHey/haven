use std::collections::BTreeMap;

use axum::{
    Json,
    extract::{Query, State},
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    AppState,
    domain::{RecordingMissingReason, RecordingState},
    recording_continuity,
};

mod continuity;

const DEFAULT_BUCKET_SECONDS: i64 = 5 * 60;
const LIFETIME_TARGET_BUCKETS: i64 = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HistoryRange {
    Bounded {
        duration: Duration,
        bucket_seconds: i64,
    },
    Lifetime,
}

impl HistoryRange {
    fn cutoff(self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        match self {
            Self::Bounded { duration, .. } => Some(now - duration),
            Self::Lifetime => None,
        }
    }

    fn bucket_seconds(self, oldest: Option<DateTime<Utc>>, now: DateTime<Utc>) -> i64 {
        match self {
            Self::Bounded { bucket_seconds, .. } => bucket_seconds,
            Self::Lifetime => lifetime_bucket_seconds(oldest, now),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, sqlx::FromRow)]
pub(crate) struct HistoryPoint {
    pub(crate) capability_id: Uuid,
    pub(crate) timestamp: DateTime<Utc>,
    pub(crate) value: f64,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct HistoryResponsePoint {
    pub(crate) capability_id: Uuid,
    pub(crate) timestamp: DateTime<Utc>,
    pub(crate) value: Option<f64>,
    pub(crate) recording_state: RecordingState,
    pub(crate) missing_reason: Option<RecordingMissingReason>,
    pub(crate) recovered_change: Option<f64>,
}

#[derive(Deserialize)]
pub(crate) struct HistoryQuery {
    capability_id: Option<Uuid>,
    range: Option<String>,
}

pub(crate) async fn get_history(
    State(state): State<AppState>,
    Query(query): Query<HistoryQuery>,
) -> Json<Vec<HistoryResponsePoint>> {
    let range = history_range(query.range.as_deref());
    let now = Utc::now();
    let cutoff = range.cutoff(now);
    let database_points = if let Some(pool) = &state.pool {
        match database_history(pool, query.capability_id, cutoff, range, now).await {
            Ok(points) => Some(points),
            Err(error) => {
                tracing::warn!(%error, "database history query failed; using memory window");
                None
            }
        }
    } else {
        None
    };
    let points = if let Some(points) = database_points {
        points
    } else {
        state
            .history
            .read()
            .await
            .iter()
            .filter(|point| {
                cutoff.is_none_or(|cutoff| point.timestamp >= cutoff)
                    && query
                        .capability_id
                        .is_none_or(|id| id == point.capability_id)
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    let oldest = points.iter().map(|point| point.timestamp).min();
    let bucket_seconds = range.bucket_seconds(oldest, now);
    let points = downsample_history(&points, bucket_seconds);
    let metadata = continuity::metadata(&state).await;
    let continuity_start = cutoff.or(oldest).unwrap_or(now);
    let continuity = recording_continuity::load(state.pool.as_ref(), continuity_start, now).await;
    Json(continuity::annotate(
        &points,
        bucket_seconds,
        now,
        &metadata,
        &continuity,
    ))
}

async fn database_history(
    pool: &sqlx::PgPool,
    capability_id: Option<Uuid>,
    cutoff: Option<DateTime<Utc>>,
    range: HistoryRange,
    now: DateTime<Utc>,
) -> Result<Vec<HistoryPoint>, sqlx::Error> {
    let oldest = if range == HistoryRange::Lifetime {
        sqlx::query_scalar::<_, Option<DateTime<Utc>>>(
            "SELECT min(recorded_at) FROM sensor_history WHERE ($1::uuid IS NULL OR capability_id = $1)",
        )
        .bind(capability_id)
        .fetch_one(pool)
        .await?
    } else {
        None
    };
    let bucket_seconds = range.bucket_seconds(oldest, now);
    sqlx::query_as::<_, HistoryPoint>(
        "SELECT capability_id, to_timestamp(floor(extract(epoch from recorded_at) / $3) * $3) AS timestamp, avg(value)::double precision AS value FROM sensor_history WHERE ($2::timestamptz IS NULL OR recorded_at >= $2) AND ($1::uuid IS NULL OR capability_id = $1) GROUP BY capability_id, floor(extract(epoch from recorded_at) / $3) ORDER BY timestamp",
    )
    .bind(capability_id)
    .bind(cutoff)
    .bind(bucket_seconds as f64)
    .fetch_all(pool)
    .await
}

pub(crate) fn history_range(range: Option<&str>) -> HistoryRange {
    match range {
        Some("7d") => HistoryRange::Bounded {
            duration: Duration::days(7),
            bucket_seconds: 30 * 60,
        },
        Some("30d") => HistoryRange::Bounded {
            duration: Duration::days(30),
            bucket_seconds: 2 * 60 * 60,
        },
        Some("12m") => HistoryRange::Bounded {
            duration: Duration::days(365),
            bucket_seconds: 24 * 60 * 60,
        },
        Some("lifetime") => HistoryRange::Lifetime,
        _ => HistoryRange::Bounded {
            duration: Duration::hours(24),
            bucket_seconds: DEFAULT_BUCKET_SECONDS,
        },
    }
}

fn lifetime_bucket_seconds(oldest: Option<DateTime<Utc>>, now: DateTime<Utc>) -> i64 {
    let span_seconds = oldest
        .map(|oldest| (now - oldest).num_seconds().max(0))
        .unwrap_or(0);
    let ideal = span_seconds.saturating_add(LIFETIME_TARGET_BUCKETS - 1) / LIFETIME_TARGET_BUCKETS;
    const FRIENDLY_BUCKETS: [i64; 14] = [
        5 * 60,
        15 * 60,
        30 * 60,
        60 * 60,
        2 * 60 * 60,
        6 * 60 * 60,
        12 * 60 * 60,
        24 * 60 * 60,
        3 * 24 * 60 * 60,
        7 * 24 * 60 * 60,
        30 * 24 * 60 * 60,
        90 * 24 * 60 * 60,
        180 * 24 * 60 * 60,
        365 * 24 * 60 * 60,
    ];
    FRIENDLY_BUCKETS
        .into_iter()
        .find(|bucket| *bucket >= ideal)
        .unwrap_or_else(|| ideal.max(DEFAULT_BUCKET_SECONDS))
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
        let now = Utc::now();
        assert_eq!(history_range(Some("24h")).bucket_seconds(None, now), 300);
        assert_eq!(history_range(Some("7d")).bucket_seconds(None, now), 1_800);
        assert_eq!(history_range(Some("30d")).bucket_seconds(None, now), 7_200);
        assert_eq!(history_range(Some("12m")).bucket_seconds(None, now), 86_400);
    }

    #[test]
    fn lifetime_has_no_cutoff_and_scales_to_the_retained_span() {
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("valid timestamp");
        let range = history_range(Some("lifetime"));

        assert_eq!(range, HistoryRange::Lifetime);
        assert_eq!(range.cutoff(now), None);
        assert_eq!(
            range.bucket_seconds(Some(now - Duration::days(1)), now),
            300
        );
        assert_eq!(
            range.bucket_seconds(Some(now - Duration::days(365)), now),
            86_400
        );
        assert_eq!(
            range.bucket_seconds(Some(now - Duration::days(3650)), now),
            2_592_000
        );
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

use std::{collections::HashMap, time::Duration as StdDuration};

use chrono::{DateTime, Duration, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{AppState, domain::RecordingMissingReason};

const HEARTBEAT_SECONDS: u64 = 10;
const OFFLINE_GRACE_SECONDS: i64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TimeRange {
    start: DateTime<Utc>,
    end: DateTime<Utc>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct RecordingContinuity {
    offline: Vec<TimeRange>,
    database_unavailable: Vec<TimeRange>,
    unavailable: HashMap<Uuid, Vec<TimeRange>>,
}

#[derive(Debug, FromRow)]
struct StoredSession {
    started_at: DateTime<Utc>,
    heartbeat_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct StoredAvailability {
    device_id: Uuid,
    recorded_at: DateTime<Utc>,
    available: bool,
}

#[derive(Debug, FromRow)]
struct StoredInterruption {
    started_at: DateTime<Utc>,
    ended_at: DateTime<Utc>,
}

impl RecordingContinuity {
    pub(crate) fn known_reason(
        &self,
        device_id: Option<Uuid>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Option<RecordingMissingReason> {
        let gap = TimeRange { start, end };
        if self.offline.iter().any(|range| intersects(*range, gap)) {
            return Some(RecordingMissingReason::HavenOffline);
        }
        if self
            .database_unavailable
            .iter()
            .any(|range| intersects(*range, gap))
        {
            return Some(RecordingMissingReason::DatabaseUnavailable);
        }
        if device_id.is_some_and(|id| {
            self.unavailable
                .get(&id)
                .is_some_and(|ranges| ranges.iter().any(|range| intersects(*range, gap)))
        }) {
            return Some(RecordingMissingReason::DeviceUnavailable);
        }
        None
    }

    pub(crate) fn reason(
        &self,
        device_id: Option<Uuid>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> RecordingMissingReason {
        self.known_reason(device_id, start, end)
            .unwrap_or(RecordingMissingReason::SourceUnavailable)
    }
}

#[cfg(test)]
impl RecordingContinuity {
    pub(crate) fn with_offline(start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        Self {
            offline: vec![TimeRange { start, end }],
            ..Self::default()
        }
    }
}

pub(crate) async fn monitor(state: AppState) {
    let Some(pool) = state.pool.clone() else {
        return;
    };
    let session_id = Uuid::new_v4();
    let mut started = false;
    let mut database_unavailable_since = None;
    let mut interval = tokio::time::interval(StdDuration::from_secs(HEARTBEAT_SECONDS));
    loop {
        interval.tick().await;
        let timestamp = Utc::now();
        let result = if started {
            heartbeat(&pool, session_id, timestamp).await
        } else {
            begin_session(
                &pool,
                session_id,
                state.started_at,
                state.previous_checkpoint_at,
            )
            .await
        };
        match result {
            Ok(()) => {
                started = true;
                if let Some(failure_started_at) = database_unavailable_since {
                    match record_database_interruption(&pool, failure_started_at, timestamp).await {
                        Ok(()) => database_unavailable_since = None,
                        Err(error) => {
                            tracing::warn!(%error, "recording database interruption could not be saved")
                        }
                    }
                }
            }
            Err(error) => {
                database_unavailable_since.get_or_insert(timestamp);
                tracing::warn!(%error, "recording continuity heartbeat failed");
            }
        }
    }
}

async fn record_database_interruption(
    pool: &PgPool,
    started_at: DateTime<Utc>,
    ended_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO recording_interruptions (id, started_at, ended_at, reason) VALUES ($1, $2, $3, 'database_unavailable')",
    )
    .bind(Uuid::new_v4())
    .bind(started_at)
    .bind(ended_at)
    .execute(pool)
    .await?;
    Ok(())
}

async fn begin_session(
    pool: &PgPool,
    session_id: Uuid,
    started_at: DateTime<Utc>,
    previous_checkpoint_at: Option<DateTime<Utc>>,
) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let session_count = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM recording_sessions")
        .fetch_one(&mut *transaction)
        .await?;
    if session_count == 0
        && let Some(previous) = previous_checkpoint_at
        && started_at - previous > Duration::seconds(OFFLINE_GRACE_SECONDS)
    {
        sqlx::query(
            "INSERT INTO recording_sessions (id, started_at, heartbeat_at, ended_at) VALUES ($1, $2, $2, $2)",
        )
        .bind(Uuid::new_v4())
        .bind(previous)
        .execute(&mut *transaction)
        .await?;
    }
    sqlx::query(
        "UPDATE recording_sessions SET ended_at = heartbeat_at WHERE ended_at IS NULL AND id <> $1",
    )
    .bind(session_id)
    .execute(&mut *transaction)
    .await?;
    sqlx::query(
        "INSERT INTO recording_sessions (id, started_at, heartbeat_at) VALUES ($1, $2, $2) ON CONFLICT (id) DO UPDATE SET heartbeat_at = EXCLUDED.heartbeat_at",
    )
    .bind(session_id)
    .bind(started_at)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await
}

async fn heartbeat(
    pool: &PgPool,
    session_id: Uuid,
    timestamp: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE recording_sessions SET heartbeat_at = $2 WHERE id = $1")
        .bind(session_id)
        .bind(timestamp)
        .execute(pool)
        .await?;
    Ok(())
}

pub(crate) async fn load(
    pool: Option<&PgPool>,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> RecordingContinuity {
    let Some(pool) = pool else {
        return RecordingContinuity::default();
    };
    let mut database_query_failed = false;
    let sessions = match sqlx::query_as::<_, StoredSession>(
        "SELECT started_at, heartbeat_at FROM recording_sessions WHERE heartbeat_at >= $1 - interval '1 day' AND started_at <= $2 ORDER BY started_at",
    )
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await {
        Ok(sessions) => sessions,
        Err(error) => {
            database_query_failed = true;
            tracing::warn!(%error, "recording sessions query failed");
            Vec::new()
        }
    };
    let availability = match sqlx::query_as::<_, StoredAvailability>(
        "WITH relevant AS (SELECT device_id, created_at AS recorded_at, (value #>> '{}')::boolean AS available FROM events WHERE event_type = 'device_availability_changed' AND created_at >= $1 AND created_at <= $2 UNION ALL (SELECT DISTINCT ON (device_id) device_id, created_at AS recorded_at, (value #>> '{}')::boolean AS available FROM events WHERE event_type = 'device_availability_changed' AND created_at < $1 ORDER BY device_id, created_at DESC)) SELECT device_id, recorded_at, available FROM relevant ORDER BY device_id, recorded_at",
    )
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await {
        Ok(availability) => availability,
        Err(error) => {
            database_query_failed = true;
            tracing::warn!(%error, "device availability history query failed");
            Vec::new()
        }
    };
    let database_unavailable = match sqlx::query_as::<_, StoredInterruption>(
        "SELECT started_at, ended_at FROM recording_interruptions WHERE ended_at >= $1 AND started_at <= $2 ORDER BY started_at",
    )
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await {
        Ok(interruptions) => interruptions,
        Err(error) => {
            database_query_failed = true;
            tracing::warn!(%error, "recording interruptions query failed");
            Vec::new()
        }
    };
    let mut database_unavailable = database_unavailable
        .into_iter()
        .map(|interruption| TimeRange {
            start: interruption.started_at,
            end: interruption.ended_at,
        })
        .collect::<Vec<_>>();
    if database_query_failed {
        database_unavailable.push(TimeRange { start, end });
    }
    RecordingContinuity {
        offline: offline_ranges(&sessions),
        database_unavailable,
        unavailable: unavailable_ranges(&availability, start, end),
    }
}

fn offline_ranges(sessions: &[StoredSession]) -> Vec<TimeRange> {
    sessions
        .windows(2)
        .filter_map(|pair| {
            let start = pair[0].heartbeat_at;
            let end = pair[1].started_at;
            (end - start > Duration::seconds(OFFLINE_GRACE_SECONDS))
                .then_some(TimeRange { start, end })
        })
        .collect()
}

fn unavailable_ranges(
    events: &[StoredAvailability],
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> HashMap<Uuid, Vec<TimeRange>> {
    let mut grouped = HashMap::<Uuid, Vec<&StoredAvailability>>::new();
    for event in events {
        grouped.entry(event.device_id).or_default().push(event);
    }
    grouped
        .into_iter()
        .filter_map(|(device_id, events)| {
            let mut opened = None;
            let mut ranges = Vec::new();
            for event in events {
                if event.available {
                    if let Some(range_start) = opened.take() {
                        ranges.push(TimeRange {
                            start: range_start,
                            end: event.recorded_at,
                        });
                    }
                } else if opened.is_none() {
                    opened = Some(event.recorded_at.max(start));
                }
            }
            if let Some(range_start) = opened {
                ranges.push(TimeRange {
                    start: range_start,
                    end,
                });
            }
            (!ranges.is_empty()).then_some((device_id, ranges))
        })
        .collect()
}

fn intersects(left: TimeRange, right: TimeRange) -> bool {
    left.start < right.end && right.start < left.end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timestamp(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000 + seconds, 0).expect("timestamp")
    }

    #[test]
    fn gaps_between_process_sessions_are_haven_outages() {
        let sessions = [
            StoredSession {
                started_at: timestamp(0),
                heartbeat_at: timestamp(60),
            },
            StoredSession {
                started_at: timestamp(300),
                heartbeat_at: timestamp(360),
            },
        ];
        assert_eq!(
            offline_ranges(&sessions),
            vec![TimeRange {
                start: timestamp(60),
                end: timestamp(300),
            }]
        );
    }

    #[test]
    fn device_unavailability_is_used_when_haven_was_running() {
        let device_id = Uuid::new_v4();
        let events = [
            StoredAvailability {
                device_id,
                recorded_at: timestamp(60),
                available: false,
            },
            StoredAvailability {
                device_id,
                recorded_at: timestamp(300),
                available: true,
            },
        ];
        let continuity = RecordingContinuity {
            offline: Vec::new(),
            database_unavailable: Vec::new(),
            unavailable: unavailable_ranges(&events, timestamp(0), timestamp(600)),
        };
        assert_eq!(
            continuity.reason(Some(device_id), timestamp(100), timestamp(200)),
            RecordingMissingReason::DeviceUnavailable
        );
    }

    #[test]
    fn haven_outage_takes_priority_over_device_state() {
        let device_id = Uuid::new_v4();
        let range = TimeRange {
            start: timestamp(60),
            end: timestamp(300),
        };
        let continuity = RecordingContinuity {
            offline: vec![range],
            database_unavailable: vec![range],
            unavailable: HashMap::from([(device_id, vec![range])]),
        };
        assert_eq!(
            continuity.reason(Some(device_id), timestamp(100), timestamp(200)),
            RecordingMissingReason::HavenOffline
        );
    }

    #[test]
    fn database_outage_is_distinct_from_a_source_gap() {
        let continuity = RecordingContinuity {
            offline: Vec::new(),
            database_unavailable: vec![TimeRange {
                start: timestamp(60),
                end: timestamp(300),
            }],
            unavailable: HashMap::new(),
        };
        assert_eq!(
            continuity.reason(None, timestamp(100), timestamp(200)),
            RecordingMissingReason::DatabaseUnavailable
        );
        assert_eq!(
            continuity.known_reason(None, timestamp(400), timestamp(500)),
            None
        );
    }
}

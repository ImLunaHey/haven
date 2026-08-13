use std::collections::HashMap;

use chrono::{DateTime, Duration, Timelike, Utc};
use chrono_tz::Tz;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::EnergyConfig,
    domain::{EnergyForecast, EnergyForecastConfidence, EnergyOverview, EnergyProjection, Home},
    recording_continuity::{self, RecordingContinuity},
};

use super::forecast_profile::{Prediction, WeeklyProfile};

mod points;

#[derive(Clone, Copy)]
struct ProjectionContext<'a> {
    now: DateTime<Utc>,
    timezone: Tz,
    expected_samples_per_hour: i64,
    continuity: &'a RecordingContinuity,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct StoredEnergySample {
    scope_id: Uuid,
    recorded_at: DateTime<Utc>,
    measured_power_w: Option<f64>,
    known_power_w: Option<f64>,
    recorded_coverage_percent: Option<f64>,
    sample_count: i64,
    measured_count: i64,
    known_count: i64,
    coverage_count: i64,
}

const LOAD_SAMPLES_QUERY: &str = "SELECT scope_id, date_trunc('hour', recorded_at) AS recorded_at, avg(measured_power_w)::double precision AS measured_power_w, avg(known_power_w)::double precision AS known_power_w, avg(recorded_coverage_percent)::double precision AS recorded_coverage_percent, count(*)::bigint AS sample_count, count(measured_power_w)::bigint AS measured_count, count(known_power_w)::bigint AS known_count, count(recorded_coverage_percent)::bigint AS coverage_count FROM energy_samples WHERE recorded_at >= $1 GROUP BY scope_id, date_trunc('hour', recorded_at) ORDER BY recorded_at";

impl StoredEnergySample {
    fn recorded_power_w(&self, expected_samples_per_hour: i64) -> Option<f64> {
        (self.sample_count >= expected_samples_per_hour && self.measured_count == self.sample_count)
            .then_some(self.measured_power_w)
            .flatten()
            .map(|value| value.max(0.0))
    }

    fn known_power_w(&self, expected_samples_per_hour: i64) -> Option<f64> {
        (self.sample_count >= expected_samples_per_hour && self.known_count == self.sample_count)
            .then_some(self.known_power_w)
            .flatten()
            .map(|value| value.max(0.0))
    }

    fn recorded_coverage_percent(&self, expected_samples_per_hour: i64) -> Option<f64> {
        (self.sample_count >= expected_samples_per_hour && self.coverage_count == self.sample_count)
            .then_some(self.recorded_coverage_percent)
            .flatten()
            .map(|value| value.clamp(0.0, 100.0))
    }
}

pub(crate) async fn build(
    pool: Option<&PgPool>,
    home: &Home,
    overview: &EnergyOverview,
    config: &EnergyConfig,
) -> EnergyForecast {
    let now = Utc::now();
    let timezone = config
        .forecast_timezone
        .parse::<Tz>()
        .unwrap_or(chrono_tz::UTC);
    let samples = load_samples(pool, config.forecast_history_days, now).await;
    let expected_samples_per_hour = expected_samples_per_hour(config.sample_interval_seconds);
    let continuity = recording_continuity::load(
        pool,
        now - Duration::days(i64::from(config.forecast_history_days)),
        now,
    )
    .await;
    let by_scope = group_samples(samples);
    let projection_context = ProjectionContext {
        now,
        timezone,
        expected_samples_per_hour,
        continuity: &continuity,
    };
    let room_power = overview
        .rooms
        .iter()
        .map(|room| (room.id, room.power_w))
        .collect::<HashMap<_, _>>();

    EnergyForecast {
        generated_at: now,
        timezone: timezone.name().into(),
        home: project(
            home.id,
            &home.name,
            overview.home_consumption_w,
            by_scope
                .get(&home.id)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            projection_context,
        ),
        rooms: home
            .rooms
            .iter()
            .map(|room| {
                project(
                    room.id,
                    &room.name,
                    room_power.get(&room.id).copied().unwrap_or_default(),
                    by_scope
                        .get(&room.id)
                        .map(Vec::as_slice)
                        .unwrap_or_default(),
                    projection_context,
                )
            })
            .collect(),
        meters: overview
            .devices
            .iter()
            .map(|meter| {
                project(
                    meter.id,
                    &meter.name,
                    meter.power_w,
                    by_scope
                        .get(&meter.id)
                        .map(Vec::as_slice)
                        .unwrap_or_default(),
                    projection_context,
                )
            })
            .collect(),
    }
}

async fn load_samples(
    pool: Option<&PgPool>,
    history_days: u32,
    now: DateTime<Utc>,
) -> Vec<StoredEnergySample> {
    let Some(pool) = pool else {
        return Vec::new();
    };
    let cutoff = now - Duration::days(i64::from(history_days));
    match sqlx::query_as::<_, StoredEnergySample>(LOAD_SAMPLES_QUERY)
        .bind(cutoff)
        .fetch_all(pool)
        .await
    {
        Ok(samples) => samples,
        Err(error) => {
            tracing::warn!(%error, "energy forecast history query failed; using current load");
            Vec::new()
        }
    }
}

fn group_samples(samples: Vec<StoredEnergySample>) -> HashMap<Uuid, Vec<StoredEnergySample>> {
    let mut grouped = HashMap::<Uuid, Vec<StoredEnergySample>>::new();
    for sample in samples {
        grouped.entry(sample.scope_id).or_default().push(sample);
    }
    grouped
}

fn project(
    scope_id: Uuid,
    name: &str,
    current_power_w: f64,
    samples: &[StoredEnergySample],
    context: ProjectionContext<'_>,
) -> EnergyProjection {
    let profile = WeeklyProfile::from_observations(
        samples.iter().filter_map(|sample| {
            context
                .continuity
                .known_reason(
                    Some(scope_id),
                    sample.recorded_at,
                    sample.recorded_at + Duration::hours(1),
                )
                .is_none()
                .then(|| sample.recorded_power_w(context.expected_samples_per_hour))
                .flatten()
                .map(|power| (sample.recorded_at, power))
        }),
        context.timezone,
    );
    let start = context
        .now
        .with_minute(0)
        .and_then(|timestamp| timestamp.with_second(0))
        .and_then(|timestamp| timestamp.with_nanosecond(0))
        .unwrap_or(context.now);
    let prediction = |offset: i64| {
        profile.prediction(
            start + Duration::hours(offset),
            current_power_w,
            context.timezone,
        )
    };
    let points = points::build(
        scope_id,
        start,
        samples,
        points::PointSpec {
            horizon_hours: 24,
            interval_hours: 1,
            expected_samples_per_hour: context.expected_samples_per_hour,
        },
        &prediction,
        context.continuity,
    );
    let points_7d = points::build(
        scope_id,
        start,
        samples,
        points::PointSpec {
            horizon_hours: 7 * 24,
            interval_hours: 4,
            expected_samples_per_hour: context.expected_samples_per_hour,
        },
        &prediction,
        context.continuity,
    );
    let points_30d = points::build(
        scope_id,
        start,
        samples,
        points::PointSpec {
            horizon_hours: 30 * 24,
            interval_hours: 12,
            expected_samples_per_hour: context.expected_samples_per_hour,
        },
        &prediction,
        context.continuity,
    );

    EnergyProjection {
        scope_id,
        name: name.into(),
        confidence: confidence(profile.learned_days),
        learned_days: profile.learned_days,
        next_24h_kwh: projected_energy(24, &prediction),
        next_7d_kwh: projected_energy(7 * 24, &prediction),
        next_30d_kwh: projected_energy(30 * 24, &prediction),
        points,
        points_7d,
        points_30d,
    }
}

fn expected_samples_per_hour(sample_interval_seconds: u64) -> i64 {
    3_600_u64
        .div_ceil(sample_interval_seconds.max(1))
        .max(1)
        .try_into()
        .unwrap_or(i64::MAX)
}

fn projected_energy(hours: i64, prediction: &impl Fn(i64) -> Prediction) -> f64 {
    (1..=hours)
        .map(|offset| prediction(offset).power_w)
        .sum::<f64>()
        / 1_000.0
}

fn confidence(learned_days: u32) -> EnergyForecastConfidence {
    match learned_days {
        21.. => EnergyForecastConfidence::High,
        7.. => EnergyForecastConfidence::Medium,
        _ => EnergyForecastConfidence::Low,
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

    fn context(
        now: DateTime<Utc>,
        expected_samples_per_hour: i64,
        continuity: &RecordingContinuity,
    ) -> ProjectionContext<'_> {
        ProjectionContext {
            now,
            timezone: chrono_tz::UTC,
            expected_samples_per_hour,
            continuity,
        }
    }

    #[test]
    fn sparse_forecasts_are_low_confidence_and_fall_back_to_current_load() {
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let projection = project(
            Uuid::nil(),
            "Home",
            100.0,
            &[],
            context(now, 1, &RecordingContinuity::default()),
        );

        assert_eq!(projection.confidence, EnergyForecastConfidence::Low);
        assert_eq!(projection.learned_days, 0);
        assert!((projection.next_24h_kwh - 2.4).abs() < 0.000_001);
        assert_eq!(projection.points.len(), 24);
        assert_eq!(projection.points_7d.len(), 42);
        assert_eq!(projection.points_30d.len(), 60);
        assert!(
            projection
                .points
                .iter()
                .all(|point| point.duration_hours == 1)
        );
        assert!(
            projection
                .points_7d
                .iter()
                .all(|point| point.duration_hours == 4)
        );
        assert!(
            projection
                .points_30d
                .iter()
                .all(|point| point.duration_hours == 12)
        );
        assert_eq!(
            projection
                .points
                .iter()
                .filter(|point| point.measured_power_w.is_some())
                .count(),
            0
        );
        assert_eq!(
            projection
                .points
                .iter()
                .filter(|point| point.estimated_power_w.is_some())
                .count(),
            12
        );
        assert_eq!(
            projection
                .points
                .iter()
                .filter(|point| point.power_w.is_none())
                .count(),
            12
        );
    }

    #[test]
    fn confidence_and_profile_improve_as_distinct_days_accumulate() {
        let scope_id = Uuid::new_v4();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let samples = (0..21)
            .map(|day| sample(scope_id, now - Duration::days(day), 250.0))
            .collect::<Vec<_>>();
        let projection = project(
            scope_id,
            "Office",
            250.0,
            &samples,
            context(now, 1, &RecordingContinuity::default()),
        );

        assert_eq!(projection.confidence, EnergyForecastConfidence::High);
        assert_eq!(projection.learned_days, 21);
        assert!((projection.next_7d_kwh - 42.0).abs() < 0.000_001);
    }

    #[test]
    fn missing_history_does_not_train_the_forecast_profile() {
        let scope_id = Uuid::new_v4();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let samples = (0..21)
            .map(|day| StoredEnergySample {
                scope_id,
                recorded_at: now - Duration::days(day),
                measured_power_w: None,
                known_power_w: None,
                recorded_coverage_percent: Some(0.0),
                sample_count: 1,
                measured_count: 0,
                known_count: 0,
                coverage_count: 1,
            })
            .collect::<Vec<_>>();
        let projection = project(
            scope_id,
            "Office",
            100.0,
            &samples,
            context(now, 1, &RecordingContinuity::default()),
        );

        assert_eq!(projection.learned_days, 0);
        assert_eq!(projection.confidence, EnergyForecastConfidence::Low);
        assert!((projection.next_24h_kwh - 2.4).abs() < 0.000_001);
        assert!(!LOAD_SAMPLES_QUERY.contains("estimated_power_w"));
    }

    #[test]
    fn a_partial_hour_does_not_train_the_forecast_profile() {
        let scope_id = Uuid::new_v4();
        let now = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        let partial = StoredEnergySample {
            scope_id,
            recorded_at: now,
            measured_power_w: Some(100.0),
            known_power_w: Some(100.0),
            recorded_coverage_percent: Some(100.0),
            sample_count: 12,
            measured_count: 11,
            known_count: 12,
            coverage_count: 12,
        };

        let projection = project(
            scope_id,
            "Office",
            50.0,
            &[partial],
            context(now, 12, &RecordingContinuity::default()),
        );

        assert_eq!(projection.learned_days, 0);
        assert_eq!(projection.points[11].measured_power_w, None);
    }
}

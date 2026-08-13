use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    AppState,
    domain::{
        EnergyMeterDetail, EnergyMeterHistoryPoint, EnergyMeterRelation, EnergyMeterSetup,
        EnergyMeterStatus, RecordingState,
    },
    recording_continuity,
};

use super::{
    build_energy_overview_with_poe,
    meter_history::{self, StoredPoint},
    providers,
};

type ApiError = (StatusCode, String);

#[derive(Debug, Deserialize)]
pub(crate) struct DetailQuery {
    range: Option<String>,
}

#[derive(Clone, Copy)]
struct RangeSpec {
    label: &'static str,
    duration: Duration,
    bucket_minutes: u32,
    query: &'static str,
}

struct MeterConfiguration {
    parent: Option<EnergyMeterRelation>,
    children: Vec<EnergyMeterRelation>,
    setup: Option<EnergyMeterSetup>,
}

pub(crate) async fn get(
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
    Query(query): Query<DetailQuery>,
) -> Result<Json<EnergyMeterDetail>, ApiError> {
    let range = range_spec(query.range.as_deref())?;
    build_detail(&state, device_id, range).await.map(Json)
}

async fn build_detail(
    state: &AppState,
    device_id: Uuid,
    range: RangeSpec,
) -> Result<EnergyMeterDetail, ApiError> {
    let pool = state.pool.as_ref().ok_or_else(database_required)?;
    let home = state.home.read().await.clone();
    let poe = state.poe_loads.read().await.clone();
    let config = state.config.load().energy.clone();
    let overview = build_energy_overview_with_poe(&home, &poe, &HashMap::new(), &config);
    let meter = overview
        .devices
        .iter()
        .find(|meter| meter.id == device_id)
        .ok_or((
            StatusCode::NOT_FOUND,
            "That power meter is no longer available.".into(),
        ))?;
    let location = home.rooms.iter().find_map(|room| {
        room.devices
            .iter()
            .find(|device| device.id == device_id)
            .map(|device| (room.name.clone(), device.available))
    });
    let (room_name, available) = location.unwrap_or_else(|| ("Unknown room".into(), false));
    let names = overview
        .devices
        .iter()
        .map(|item| (item.id, item.name.clone()))
        .collect();
    let now = Utc::now();
    let stored =
        meter_history::load_points(pool, device_id, now - range.duration * 2, range.query).await?;
    let continuity = recording_continuity::load(Some(pool), now - range.duration * 2, now).await;
    let last_recorded_at = meter_history::load_last_recorded_at(pool, device_id).await?;
    let (previous, current): (Vec<_>, Vec<_>) = stored
        .into_iter()
        .partition(|point| point.timestamp < now - range.duration);
    let tariff = resolve_tariff(state, &config).await;
    let expected_samples_per_bucket =
        expected_samples_per_bucket(range.bucket_minutes, config.sample_interval_seconds);
    let statistics = meter_history::statistics(
        &current,
        &previous,
        device_id,
        &continuity,
        meter_history::StatisticsSpec {
            minutes: range.bucket_minutes,
            expected_samples_per_bucket,
            expected_buckets: (range.duration.num_minutes() / i64::from(range.bucket_minutes))
                .try_into()
                .unwrap_or(usize::MAX),
            rate: tariff.unit_rate_minor_per_kwh,
        },
    );
    let (status, status_message) = meter_health(
        &current,
        meter.power_w,
        last_recorded_at,
        config.sample_interval_seconds,
        expected_samples_per_bucket,
        now,
    );
    let meter_configuration = meter_configuration(&config, device_id, &names);

    Ok(EnergyMeterDetail {
        device_id,
        name: meter.name.clone(),
        room_name,
        available,
        current_power_w: meter.power_w,
        home_contribution_w: meter.home_contribution_w,
        downstream_unmetered_w: meter.downstream_unmetered_w,
        parent: meter_configuration.parent,
        children: meter_configuration.children,
        setup: meter_configuration.setup,
        status,
        status_message,
        last_recorded_at,
        range: range.label.into(),
        unit_rate_minor_per_kwh: tariff.unit_rate_minor_per_kwh,
        currency: tariff.currency,
        statistics,
        points: meter_history::points(
            &current,
            device_id,
            now - range.duration,
            now,
            range.bucket_minutes,
            expected_samples_per_bucket,
            &continuity,
        ),
        forecast: forecast_points(
            &current,
            meter.power_w,
            range,
            expected_samples_per_bucket,
            now,
        ),
        hierarchy_changes: meter_history::topology_changes(pool, device_id, &names).await?,
        setup_changes: meter_history::setup_changes(pool, device_id, &names).await?,
    })
}

fn meter_configuration(
    config: &crate::config::EnergyConfig,
    device_id: Uuid,
    names: &HashMap<Uuid, String>,
) -> MeterConfiguration {
    let parent = config
        .meter_links
        .iter()
        .find(|link| link.child_device_id == device_id)
        .and_then(|link| relation(link.parent_device_id, names));
    let children = config
        .meter_links
        .iter()
        .filter(|link| link.parent_device_id == device_id)
        .filter_map(|link| relation(link.child_device_id, names))
        .collect();
    let setup = config
        .meter_setups
        .iter()
        .find(|setup| setup.device_id == device_id)
        .map(|setup| EnergyMeterSetup {
            device_id,
            placement: setup.placement,
            label: setup.label.clone(),
        });
    MeterConfiguration {
        parent,
        children,
        setup,
    }
}

fn database_required() -> ApiError {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "Meter history requires the database.".into(),
    )
}

async fn resolve_tariff(
    state: &AppState,
    config: &crate::config::EnergyConfig,
) -> crate::domain::EnergyTariff {
    let settings = state.energy_tariff.read().await.clone();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap_or_default();
    providers::resolve(
        &client,
        &settings,
        &config.tariff_providers,
        &config.forecast_timezone,
    )
    .await
}

fn range_spec(value: Option<&str>) -> Result<RangeSpec, ApiError> {
    let (label, hours, minutes, query) = match value.unwrap_or("24h") {
        "24h" => ("24h", 24, 15, meter_history::QUERY_15_MINUTES),
        "7d" => ("7d", 7 * 24, 60, meter_history::QUERY_HOURLY),
        "30d" => ("30d", 30 * 24, 240, meter_history::QUERY_FOUR_HOURS),
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "Range must be 24h, 7d or 30d.".into(),
            ));
        }
    };
    Ok(RangeSpec {
        label,
        duration: Duration::hours(hours),
        bucket_minutes: minutes,
        query,
    })
}

fn forecast_points(
    points: &[StoredPoint],
    current_w: f64,
    range: RangeSpec,
    expected_samples_per_bucket: i64,
    now: DateTime<Utc>,
) -> Vec<EnergyMeterHistoryPoint> {
    let count = match range.label {
        "24h" => 24,
        "7d" => 28,
        _ => 30,
    };
    let duration_minutes = match range.label {
        "24h" => 60,
        "7d" => 360,
        _ => 1_440,
    };
    let powers = points
        .iter()
        .filter_map(|point| point.recorded_power_w(expected_samples_per_bucket))
        .collect::<Vec<_>>();
    let average = if powers.is_empty() {
        current_w
    } else {
        powers.iter().sum::<f64>() / powers.len() as f64
    };
    (1..=count)
        .map(|offset| EnergyMeterHistoryPoint {
            timestamp: now + Duration::minutes(i64::from(duration_minutes * offset)),
            measured_power_w: None,
            estimated_power_w: Some((average * 0.7 + current_w * 0.3).max(0.0)),
            duration_minutes,
            recording_state: RecordingState::Estimated,
            missing_reason: None,
        })
        .collect()
}

fn meter_health(
    points: &[StoredPoint],
    current_w: f64,
    last: Option<DateTime<Utc>>,
    interval: u64,
    expected_samples_per_bucket: i64,
    now: DateTime<Utc>,
) -> (EnergyMeterStatus, String) {
    if last.is_none_or(|last| {
        now - last > Duration::seconds(i64::try_from(interval * 3).unwrap_or(900))
    }) {
        return (
            EnergyMeterStatus::Silent,
            "No recent sample; the graph preserves the gap.".into(),
        );
    }
    if points.len() < 12 {
        return (
            EnergyMeterStatus::Collecting,
            "Collecting a baseline for comparisons and unusual-use detection.".into(),
        );
    }
    let powers = points
        .iter()
        .filter_map(|point| point.recorded_power_w(expected_samples_per_bucket))
        .collect::<Vec<_>>();
    if powers.len() < 12 {
        return (
            EnergyMeterStatus::Collecting,
            "Collecting a baseline for comparisons and unusual-use detection.".into(),
        );
    }
    let average = powers.iter().sum::<f64>() / powers.len() as f64;
    let variance = points
        .iter()
        .filter_map(|point| point.recorded_power_w(expected_samples_per_bucket))
        .map(|power| (power - average).powi(2))
        .sum::<f64>()
        / powers.len() as f64;
    if current_w > average + variance.sqrt() * 3.0 && current_w > average * 1.5 {
        (
            EnergyMeterStatus::Unusual,
            "Current demand is unusually high for this meter's recent baseline.".into(),
        )
    } else {
        (
            EnergyMeterStatus::Live,
            "Live readings are arriving normally.".into(),
        )
    }
}

fn expected_samples_per_bucket(bucket_minutes: u32, sample_interval_seconds: u64) -> i64 {
    let bucket_seconds = u64::from(bucket_minutes) * 60;
    let interval = sample_interval_seconds.max(1);
    bucket_seconds
        .div_ceil(interval)
        .max(1)
        .try_into()
        .unwrap_or(i64::MAX)
}

fn relation(id: Uuid, names: &HashMap<Uuid, String>) -> Option<EnergyMeterRelation> {
    names.get(&id).map(|name| EnergyMeterRelation {
        device_id: id,
        name: name.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_supported_ranges() {
        assert_eq!(range_spec(Some("7d")).expect("range").bucket_minutes, 60);
        assert!(range_spec(Some("year")).is_err());
    }

    #[test]
    fn meter_forecasts_learn_only_from_recorded_power() {
        let now = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let range = range_spec(Some("24h")).expect("range");
        let historical_estimate = StoredPoint {
            timestamp: now - Duration::hours(1),
            measured_power_w: None,
            sample_count: 1,
            measured_count: 0,
        };

        let forecast = forecast_points(&[historical_estimate], 100.0, range, 1, now);

        assert!(
            forecast
                .iter()
                .all(|point| point.estimated_power_w == Some(100.0))
        );
        assert!(forecast.iter().all(|point| point.timestamp > now));
    }

    #[test]
    fn bucket_expectations_follow_the_sampling_interval() {
        assert_eq!(expected_samples_per_bucket(15, 300), 3);
        assert_eq!(expected_samples_per_bucket(15, 1_800), 1);
    }
}

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Duration, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::domain::{
    EnergyCoverageReport, EnergyDataIssue, EnergyDataIssueSeverity, EnergyMeterCandidate,
    EnergyMeterLink, EnergyMeterParentSuggestion, EnergyMeterQuality, EnergyMeterQualityStatus,
    EnergyMeterSetup, EnergyOverview,
};
use crate::recording_continuity::{self, RecordingContinuity};

#[derive(Debug, Clone, FromRow)]
struct MeterSample {
    scope_id: Uuid,
    recorded_at: DateTime<Utc>,
    power_w: f64,
}

const QUALITY_QUERY: &str = "SELECT scope_id, recorded_at, measured_power_w::double precision AS power_w FROM energy_samples WHERE scope_kind = 'device' AND recorded_at >= now() - interval '24 hours' AND measured_power_w IS NOT NULL ORDER BY scope_id, recorded_at";

pub(super) async fn analyse(
    pool: Option<&PgPool>,
    meters: &[EnergyMeterCandidate],
    links: &[EnergyMeterLink],
    setups: &[EnergyMeterSetup],
    overview: &EnergyOverview,
    sample_interval_seconds: u64,
) -> (Vec<EnergyMeterQuality>, EnergyCoverageReport) {
    let samples = load_samples(pool).await;
    let now = Utc::now();
    let continuity = recording_continuity::load(pool, now - Duration::hours(24), now).await;
    let grouped = grouped_recorded_samples(&samples, &continuity, sample_interval_seconds);
    let configured = setups
        .iter()
        .map(|setup| setup.device_id)
        .collect::<HashSet<_>>();
    let parented = links
        .iter()
        .map(|link| link.child_device_id)
        .collect::<HashSet<_>>();
    let expected = (86_400 / sample_interval_seconds.max(1)).max(1) as usize;
    let quality = meters
        .iter()
        .map(|meter| {
            let readings = grouped
                .get(&meter.device_id)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let first = readings.first().map(|sample| sample.recorded_at);
            let last = readings.last().map(|sample| sample.recorded_at);
            let recording_coverage = readings.len().min(expected) as f64 / expected as f64 * 100.0;
            let status = quality_status(
                configured.contains(&meter.device_id),
                last,
                sample_interval_seconds,
                now,
                readings,
                meter.power_w,
            );
            EnergyMeterQuality {
                device_id: meter.device_id,
                status,
                first_recorded_at: first,
                last_recorded_at: last,
                recording_coverage_percent: recording_coverage,
                suggested_parent: (!parented.contains(&meter.device_id))
                    .then(|| suggested_parent(meter, meters, setups, &grouped))
                    .flatten(),
            }
        })
        .collect::<Vec<_>>();
    let report = coverage_report(meters, setups, overview, &quality);
    (quality, report)
}

async fn load_samples(pool: Option<&PgPool>) -> Vec<MeterSample> {
    let Some(pool) = pool else { return Vec::new() };
    sqlx::query_as::<_, MeterSample>(QUALITY_QUERY)
        .fetch_all(pool)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%error, "meter quality history query failed");
            Vec::new()
        })
}

fn grouped_recorded_samples(
    samples: &[MeterSample],
    continuity: &RecordingContinuity,
    sample_interval_seconds: u64,
) -> HashMap<Uuid, Vec<MeterSample>> {
    let mut grouped = HashMap::<Uuid, Vec<MeterSample>>::new();
    for sample in samples.iter().filter(|sample| {
        continuity
            .known_reason(
                Some(sample.scope_id),
                sample.recorded_at,
                sample.recorded_at
                    + Duration::seconds(i64::try_from(sample_interval_seconds).unwrap_or(i64::MAX)),
            )
            .is_none()
    }) {
        grouped
            .entry(sample.scope_id)
            .or_default()
            .push(sample.clone());
    }
    grouped
}

fn quality_status(
    configured: bool,
    last: Option<DateTime<Utc>>,
    interval: u64,
    now: DateTime<Utc>,
    samples: &[MeterSample],
    current_power_w: f64,
) -> EnergyMeterQualityStatus {
    if !configured {
        return EnergyMeterQualityStatus::New;
    }
    if last.is_none_or(|last| {
        now - last > Duration::seconds(i64::try_from(interval.saturating_mul(3)).unwrap_or(900))
    }) {
        return EnergyMeterQualityStatus::Silent;
    }
    if samples.len() < 12 {
        EnergyMeterQualityStatus::Learning
    } else if unusual_power(samples, current_power_w) {
        EnergyMeterQualityStatus::Unusual
    } else {
        EnergyMeterQualityStatus::Ready
    }
}

fn unusual_power(samples: &[MeterSample], current_power_w: f64) -> bool {
    let baseline = &samples[..samples.len().saturating_sub(1)];
    if baseline.len() < 12 {
        return false;
    }
    let average = baseline.iter().map(|sample| sample.power_w).sum::<f64>() / baseline.len() as f64;
    let deviation = (baseline
        .iter()
        .map(|sample| (sample.power_w - average).powi(2))
        .sum::<f64>()
        / baseline.len() as f64)
        .sqrt();
    current_power_w > average + deviation * 3.0
        && current_power_w > average * 1.5
        && current_power_w > average + 10.0
}

fn suggested_parent(
    child: &EnergyMeterCandidate,
    meters: &[EnergyMeterCandidate],
    setups: &[EnergyMeterSetup],
    samples: &HashMap<Uuid, Vec<MeterSample>>,
) -> Option<EnergyMeterParentSuggestion> {
    let child_samples = samples.get(&child.device_id)?;
    meters
        .iter()
        .filter(|parent| parent.device_id != child.device_id)
        .filter(|parent| {
            parent.room_name == child.room_name
                || setups.iter().any(|setup| {
                    setup.device_id == parent.device_id
                        && matches!(
                            setup.placement,
                            crate::domain::EnergyMeterPlacement::WholeHome
                                | crate::domain::EnergyMeterPlacement::Panel
                        )
                })
        })
        .filter_map(|parent| {
            let parent_samples = samples.get(&parent.device_id)?;
            relationship_score(child_samples, parent_samples).map(|score| (parent, score))
        })
        .filter(|(_, score)| *score >= 75.0)
        .max_by(|left, right| left.1.total_cmp(&right.1))
        .map(|(parent, score)| EnergyMeterParentSuggestion {
            parent_device_id: parent.device_id,
            parent_name: parent.name.clone(),
            confidence_percent: score,
            reason: if parent.room_name == child.room_name {
                "Its readings contain this load and both meters are in the same room.".into()
            } else {
                "Its readings consistently contain this meter's load.".into()
            },
        })
}

fn relationship_score(child: &[MeterSample], parent: &[MeterSample]) -> Option<f64> {
    let parent = parent
        .iter()
        .map(|sample| (sample.recorded_at, sample.power_w))
        .collect::<HashMap<_, _>>();
    let pairs = child
        .iter()
        .filter_map(|sample| {
            parent
                .get(&sample.recorded_at)
                .map(|power| (sample.power_w, *power))
        })
        .collect::<Vec<_>>();
    if pairs.len() < 12 {
        return None;
    }
    let contained = pairs
        .iter()
        .filter(|(child, parent)| parent + 2.0 >= *child)
        .count() as f64
        / pairs.len() as f64;
    let child_average = pairs.iter().map(|pair| pair.0).sum::<f64>() / pairs.len() as f64;
    let parent_average = pairs.iter().map(|pair| pair.1).sum::<f64>() / pairs.len() as f64;
    let correlation = correlation(&pairs)?;
    if contained < 0.8 || correlation < 0.7 || parent_average < child_average * 1.02 {
        return None;
    }
    Some((contained * 60.0 + correlation * 40.0).clamp(0.0, 100.0))
}

fn correlation(pairs: &[(f64, f64)]) -> Option<f64> {
    let child_mean = pairs.iter().map(|pair| pair.0).sum::<f64>() / pairs.len() as f64;
    let parent_mean = pairs.iter().map(|pair| pair.1).sum::<f64>() / pairs.len() as f64;
    let numerator = pairs
        .iter()
        .map(|pair| (pair.0 - child_mean) * (pair.1 - parent_mean))
        .sum::<f64>();
    let child_variance = pairs
        .iter()
        .map(|pair| (pair.0 - child_mean).powi(2))
        .sum::<f64>();
    let parent_variance = pairs
        .iter()
        .map(|pair| (pair.1 - parent_mean).powi(2))
        .sum::<f64>();
    let denominator = (child_variance * parent_variance).sqrt();
    (denominator > f64::EPSILON).then_some(numerator / denominator)
}

fn coverage_report(
    meters: &[EnergyMeterCandidate],
    setups: &[EnergyMeterSetup],
    overview: &EnergyOverview,
    quality: &[EnergyMeterQuality],
) -> EnergyCoverageReport {
    let total = overview.home_consumption_w.max(0.0);
    let percent = |power: f64| {
        if total > 0.0 {
            (power / total * 100.0).clamp(0.0, 100.0)
        } else {
            100.0
        }
    };
    let setup_ids = setups
        .iter()
        .map(|setup| setup.device_id)
        .collect::<HashSet<_>>();
    let assigned_power = overview
        .devices
        .iter()
        .filter(|device| setup_ids.contains(&device.id))
        .map(|device| device.home_contribution_w)
        .sum::<f64>();
    let recording = if quality.is_empty() {
        0.0
    } else {
        quality
            .iter()
            .map(|item| item.recording_coverage_percent)
            .sum::<f64>()
            / quality.len() as f64
    };
    let assigned = percent(assigned_power);
    let live_measured = percent(overview.measured_consumption_w);
    let modelled = percent(overview.estimated_consumption_w);
    let issues = data_issues(meters, &setup_ids, quality, overview);
    let score = (recording * 0.45 + assigned * 0.35 + live_measured * 0.2).clamp(0.0, 100.0);
    EnergyCoverageReport {
        score_percent: score,
        live_measured_percent: live_measured,
        modelled_percent: modelled,
        recording_coverage_percent: recording,
        assigned_percent: assigned,
        unknown_power_w: (total - assigned_power).max(0.0),
        issues,
    }
}

fn data_issues(
    meters: &[EnergyMeterCandidate],
    setup_ids: &HashSet<Uuid>,
    quality: &[EnergyMeterQuality],
    overview: &EnergyOverview,
) -> Vec<EnergyDataIssue> {
    let mut issues = Vec::new();
    for meter in meters {
        let meter_quality = quality
            .iter()
            .find(|quality| quality.device_id == meter.device_id);
        if !setup_ids.contains(&meter.device_id) {
            issues.push(issue(
                "new_meter",
                EnergyDataIssueSeverity::Info,
                "New meter needs setup",
                format!(
                    "Choose what {} measures and whether it sits below another meter.",
                    meter.name
                ),
                Some(meter.device_id),
            ));
        } else if meter_quality
            .is_some_and(|quality| quality.status == EnergyMeterQualityStatus::Silent)
        {
            issues.push(issue(
                "silent_meter",
                EnergyDataIssueSeverity::Critical,
                "Meter has stopped recording",
                format!("{} has missed at least three expected samples.", meter.name),
                Some(meter.device_id),
            ));
        } else if meter_quality
            .is_some_and(|quality| quality.status == EnergyMeterQualityStatus::Unusual)
        {
            issues.push(issue(
                "unusual_demand",
                EnergyDataIssueSeverity::Warning,
                "Unusual live demand",
                format!(
                    "{} is drawing substantially more power than its recent baseline.",
                    meter.name
                ),
                Some(meter.device_id),
            ));
        } else if meter_quality.is_some_and(|quality| quality.recording_coverage_percent < 75.0) {
            issues.push(issue(
                "recording_gaps",
                EnergyDataIssueSeverity::Warning,
                "Recording coverage is incomplete",
                format!("{} has substantial gaps in the last 24 hours.", meter.name),
                Some(meter.device_id),
            ));
        }
    }
    for device in &overview.devices {
        if let Some(warning) = &device.metering_warning {
            issues.push(issue(
                "overlapping_totals",
                EnergyDataIssueSeverity::Warning,
                "Downstream totals exceed their parent",
                warning.clone(),
                Some(device.id),
            ));
        }
    }
    issues
}

fn issue(
    code: &str,
    severity: EnergyDataIssueSeverity,
    title: &str,
    detail: String,
    device_id: Option<Uuid>,
) -> EnergyDataIssue {
    EnergyDataIssue {
        code: code.into(),
        severity,
        title: title.into(),
        detail,
        device_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(id: Uuid, factor: f64) -> Vec<MeterSample> {
        let start = DateTime::from_timestamp(1_800_000_000, 0).expect("timestamp");
        (0..13)
            .map(|offset| MeterSample {
                scope_id: id,
                recorded_at: start + Duration::minutes(offset * 5),
                power_w: (20 + offset) as f64 * factor,
            })
            .collect()
    }

    #[test]
    fn containing_series_is_suggested_as_parent() {
        let child = Uuid::new_v4();
        let parent = Uuid::new_v4();
        assert!(relationship_score(&samples(child, 1.0), &samples(parent, 2.0)).is_some());
        assert!(relationship_score(&samples(parent, 2.0), &samples(child, 1.0)).is_none());
    }

    #[test]
    fn unrelated_larger_series_is_not_a_parent_suggestion() {
        let child = Uuid::new_v4();
        let parent = Uuid::new_v4();
        let mut unrelated = samples(parent, 2.0);
        unrelated.reverse();
        for (index, sample) in unrelated.iter_mut().enumerate() {
            sample.recorded_at = samples(child, 1.0)[index].recorded_at;
            sample.power_w += 100.0;
        }
        assert!(relationship_score(&samples(child, 1.0), &unrelated).is_none());
    }

    #[test]
    fn unconfigured_meter_remains_new_even_when_samples_are_live() {
        assert_eq!(
            quality_status(false, Some(Utc::now()), 300, Utc::now(), &[], 50.0),
            EnergyMeterQualityStatus::New
        );
    }

    #[test]
    fn large_change_from_a_stable_baseline_is_unusual() {
        let id = Uuid::new_v4();
        let readings = samples(id, 1.0);
        assert!(unusual_power(&readings, 100.0));
        assert!(!unusual_power(&readings, 35.0));
    }

    #[test]
    fn quality_query_counts_only_recorded_meter_samples() {
        assert!(QUALITY_QUERY.contains("measured_power_w IS NOT NULL"));
        assert!(!QUALITY_QUERY.contains("estimated_power_w IS NOT NULL"));
    }

    #[test]
    fn quality_excludes_readings_that_overlap_an_outage() {
        let id = Uuid::new_v4();
        let readings = samples(id, 1.0);
        let outage = RecordingContinuity::with_offline(
            readings[2].recorded_at + Duration::seconds(1),
            readings[2].recorded_at + Duration::seconds(30),
        );

        let grouped = grouped_recorded_samples(&readings, &outage, 300);

        assert_eq!(grouped[&id].len(), readings.len() - 1);
        assert!(
            !grouped[&id]
                .iter()
                .any(|sample| sample.recorded_at == readings[2].recorded_at)
        );
    }
}

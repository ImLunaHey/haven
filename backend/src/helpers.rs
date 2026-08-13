use std::collections::HashMap;

use chrono::{DateTime, NaiveTime, Utc};
use uuid::Uuid;

use crate::domain::{CapabilityValue, HelperDefinition, HelperKind};

#[derive(Debug, Clone)]
pub struct Observation {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
}

pub fn evaluate(
    definition: &HelperDefinition,
    current: &HashMap<Uuid, CapabilityValue>,
    history: &HashMap<Uuid, Vec<Observation>>,
) -> Option<CapabilityValue> {
    evaluate_at(definition, current, history, Utc::now())
}

pub fn evaluate_at(
    definition: &HelperDefinition,
    current: &HashMap<Uuid, CapabilityValue>,
    history: &HashMap<Uuid, Vec<Observation>>,
    now: DateTime<Utc>,
) -> Option<CapabilityValue> {
    let values = definition
        .source_capability_ids
        .iter()
        .filter_map(|id| current.get(id)?.number())
        .collect::<Vec<_>>();
    match definition.kind {
        HelperKind::Threshold => threshold(definition, values.first().copied()),
        HelperKind::MinMax => {
            aggregate(definition.mode.as_deref(), &values).map(CapabilityValue::Number)
        }
        HelperKind::Derivative => samples(definition, history)
            .and_then(|samples| derivative(&samples))
            .map(CapabilityValue::Number),
        HelperKind::Integral => samples(definition, history)
            .and_then(|samples| integral(&samples, definition.mode.as_deref()))
            .map(CapabilityValue::Number),
        HelperKind::Statistics => samples(definition, history)
            .and_then(|samples| statistics(definition.mode.as_deref(), &samples))
            .map(CapabilityValue::Number),
        HelperKind::Filter => samples(definition, history)
            .and_then(|samples| moving_average(&samples))
            .map(CapabilityValue::Number),
        HelperKind::Trend => samples(definition, history)
            .and_then(|samples| derivative(&samples))
            .map(|slope| CapabilityValue::Boolean(slope > definition.upper.unwrap_or(0.0))),
        HelperKind::Group => group(definition.mode.as_deref(), definition, current),
        HelperKind::MoldIndicator => {
            mold_indicator(definition, &values).map(CapabilityValue::Number)
        }
        HelperKind::Compensation => values
            .first()
            .map(|value| polynomial(*value, &definition.coefficients))
            .map(CapabilityValue::Number),
        HelperKind::Bayesian => bayesian(definition, current).map(CapabilityValue::Boolean),
        HelperKind::Proximity => values
            .iter()
            .map(|value| value.abs())
            .reduce(f64::min)
            .map(CapabilityValue::Number),
        HelperKind::UtilityMeter => samples(definition, history)
            .and_then(|samples| utility_meter(&samples))
            .map(CapabilityValue::Number),
        HelperKind::HistoryStats => samples(definition, history)
            .and_then(|samples| history_stats(definition.mode.as_deref(), &samples))
            .map(CapabilityValue::Number),
        HelperKind::Template => template(definition.mode.as_deref(), definition, current),
        HelperKind::TimesOfDay => times_of_day(definition, now).map(CapabilityValue::Boolean),
        HelperKind::Workday => workday(definition, now).map(CapabilityValue::Boolean),
        HelperKind::Holiday => holiday(definition, now).map(CapabilityValue::Boolean),
        HelperKind::Random => random_value(definition, now).map(CapabilityValue::Number),
        HelperKind::GenericThermostat => {
            controller(definition, current, false).map(CapabilityValue::Boolean)
        }
        HelperKind::GenericHygrostat => {
            controller(definition, current, true).map(CapabilityValue::Boolean)
        }
        HelperKind::Alert => definition
            .source_capability_ids
            .first()
            .and_then(|id| current.get(id))
            .and_then(CapabilityValue::boolean)
            .map(CapabilityValue::Boolean),
        HelperKind::Timer => None,
    }
}

pub fn timer_step(remaining: f64, duration: f64) -> (f64, bool) {
    if remaining <= 0.0 {
        (duration.max(1.0), false)
    } else {
        let next = (remaining - 1.0).max(0.0);
        (next, next <= 0.0)
    }
}

fn local_datetime(
    definition: &HelperDefinition,
    now: DateTime<Utc>,
) -> chrono::DateTime<chrono_tz::Tz> {
    let timezone = definition
        .timezone
        .as_deref()
        .unwrap_or("UTC")
        .parse::<chrono_tz::Tz>()
        .unwrap_or(chrono_tz::UTC);
    now.with_timezone(&timezone)
}

fn times_of_day(definition: &HelperDefinition, now: DateTime<Utc>) -> Option<bool> {
    let start = NaiveTime::parse_from_str(definition.options.first()?, "%H:%M").ok()?;
    let end = NaiveTime::parse_from_str(definition.options.get(1)?, "%H:%M").ok()?;
    let time = local_datetime(definition, now).time();
    Some(if start <= end {
        time >= start && time < end
    } else {
        time >= start || time < end
    })
}

fn workday(definition: &HelperDefinition, now: DateTime<Utc>) -> Option<bool> {
    let local = local_datetime(definition, now);
    let weekday = local.format("%a").to_string().to_ascii_lowercase();
    let date = local.format("%Y-%m-%d").to_string();
    let included = if definition.options.is_empty() {
        matches!(weekday.as_str(), "mon" | "tue" | "wed" | "thu" | "fri")
    } else {
        definition
            .options
            .iter()
            .any(|value| value.eq_ignore_ascii_case(&weekday))
    };
    Some(
        included
            && !definition
                .options
                .iter()
                .any(|value| value == &format!("!{date}")),
    )
}

fn holiday(definition: &HelperDefinition, now: DateTime<Utc>) -> Option<bool> {
    let date = local_datetime(definition, now)
        .format("%Y-%m-%d")
        .to_string();
    Some(definition.options.contains(&date))
}

fn random_value(definition: &HelperDefinition, now: DateTime<Utc>) -> Option<f64> {
    let minimum = definition.lower.unwrap_or(0.0);
    let maximum = definition.upper.unwrap_or(100.0);
    if minimum >= maximum {
        return None;
    }
    let minute = now.timestamp().div_euclid(60) as u64;
    let mixed = minute
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    let fraction = (mixed >> 11) as f64 / ((1u64 << 53) - 1) as f64;
    Some(minimum + (maximum - minimum) * fraction)
}

fn controller(
    definition: &HelperDefinition,
    current: &HashMap<Uuid, CapabilityValue>,
    humidity: bool,
) -> Option<bool> {
    let measured = current
        .get(definition.source_capability_ids.first()?)?
        .number()?;
    let target = current
        .get(definition.source_capability_ids.get(1)?)?
        .number()?;
    let active = definition
        .output_capability_id
        .and_then(|id| current.get(&id))
        .and_then(CapabilityValue::boolean)
        .unwrap_or(false);
    let cold_tolerance = definition.lower.unwrap_or(if humidity { 2.0 } else { 0.3 });
    let hot_tolerance = definition.upper.unwrap_or(if humidity { 2.0 } else { 0.3 });
    Some(if active {
        measured < target + hot_tolerance
    } else {
        measured < target - cold_tolerance
    })
}

fn group(
    mode: Option<&str>,
    definition: &HelperDefinition,
    current: &HashMap<Uuid, CapabilityValue>,
) -> Option<CapabilityValue> {
    let states = definition
        .source_capability_ids
        .iter()
        .map(|id| current.get(id)?.boolean())
        .collect::<Option<Vec<_>>>()?;
    Some(CapabilityValue::Boolean(if mode == Some("all") {
        states.iter().all(|state| *state)
    } else {
        states.iter().any(|state| *state)
    }))
}

fn mold_indicator(definition: &HelperDefinition, values: &[f64]) -> Option<f64> {
    let [temperature, humidity, outside, ..] = values else {
        return None;
    };
    let calibration = definition.coefficients.first().copied().unwrap_or(0.7);
    let dew_point = temperature - (100.0 - humidity.clamp(0.0, 100.0)) / 5.0;
    let surface_temperature = outside + calibration.clamp(0.0, 1.0) * (temperature - outside);
    Some(((dew_point - surface_temperature + 5.0) * 10.0).clamp(0.0, 100.0))
}

fn polynomial(value: f64, coefficients: &[f64]) -> f64 {
    coefficients
        .iter()
        .enumerate()
        .map(|(power, coefficient)| coefficient * value.powi(power as i32))
        .sum()
}

fn bayesian(
    definition: &HelperDefinition,
    current: &HashMap<Uuid, CapabilityValue>,
) -> Option<bool> {
    let observations = definition
        .source_capability_ids
        .iter()
        .map(|id| match current.get(id)? {
            CapabilityValue::Boolean(value) => Some(*value),
            CapabilityValue::Number(value) => Some(*value > 0.0),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let weights = if definition.coefficients.len() == observations.len() {
        definition.coefficients.clone()
    } else {
        vec![1.0; observations.len()]
    };
    let total = weights.iter().map(|weight| weight.abs()).sum::<f64>();
    if total <= f64::EPSILON {
        return None;
    }
    let probability = observations
        .iter()
        .zip(weights)
        .filter(|(active, _)| **active)
        .map(|(_, weight)| weight.max(0.0))
        .sum::<f64>()
        / total;
    Some(probability >= definition.lower.unwrap_or(0.5))
}

fn utility_meter(samples: &[Observation]) -> Option<f64> {
    let threshold = recording_gap_threshold(samples);
    let changes = samples
        .windows(2)
        .filter(|pair| is_recorded_pair(pair, threshold))
        .map(|pair| (pair[1].value - pair[0].value).max(0.0))
        .collect::<Vec<_>>();
    (!changes.is_empty()).then(|| changes.into_iter().sum())
}

fn history_stats(mode: Option<&str>, samples: &[Observation]) -> Option<f64> {
    if samples.is_empty() {
        return None;
    }
    let threshold = recording_gap_threshold(samples);
    let recorded_pairs = samples
        .windows(2)
        .filter(|pair| is_recorded_pair(pair, threshold))
        .collect::<Vec<_>>();
    match mode.unwrap_or("ratio") {
        "count" => (!recorded_pairs.is_empty()).then(|| {
            recorded_pairs
                .iter()
                .filter(|pair| pair[0].value <= 0.0 && pair[1].value > 0.0)
                .count() as f64
        }),
        "time" => (!recorded_pairs.is_empty()).then(|| {
            recorded_pairs
                .iter()
                .filter(|pair| pair[0].value > 0.0)
                .map(|pair| (pair[1].timestamp - pair[0].timestamp).num_seconds().max(0) as f64)
                .sum()
        }),
        _ => Some(
            samples.iter().filter(|sample| sample.value > 0.0).count() as f64 * 100.0
                / samples.len() as f64,
        ),
    }
}

fn template(
    mode: Option<&str>,
    definition: &HelperDefinition,
    current: &HashMap<Uuid, CapabilityValue>,
) -> Option<CapabilityValue> {
    if matches!(mode, Some("any" | "all")) {
        return group(mode, definition, current);
    }
    let values = definition
        .source_capability_ids
        .iter()
        .filter_map(|id| current.get(id)?.number())
        .collect::<Vec<_>>();
    aggregate(mode, &values).map(CapabilityValue::Number)
}

fn samples(
    definition: &HelperDefinition,
    history: &HashMap<Uuid, Vec<Observation>>,
) -> Option<Vec<Observation>> {
    let source = definition.source_capability_ids.first()?;
    let values = history.get(source)?;
    let start = values.len().saturating_sub(definition.window.max(2));
    Some(values[start..].to_vec())
}

fn threshold(definition: &HelperDefinition, value: Option<f64>) -> Option<CapabilityValue> {
    let value = value?;
    let above = definition.lower.is_some_and(|limit| value > limit);
    let below = definition.upper.is_some_and(|limit| value < limit);
    Some(CapabilityValue::Boolean(
        match (definition.lower, definition.upper) {
            (Some(_), Some(_)) => above && below,
            (Some(_), None) => above,
            (None, Some(_)) => below,
            (None, None) => false,
        },
    ))
}

fn aggregate(mode: Option<&str>, values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    match mode.unwrap_or("mean") {
        "min" => values.iter().copied().reduce(f64::min),
        "max" => values.iter().copied().reduce(f64::max),
        "sum" => Some(values.iter().sum()),
        "range" => Some(
            values.iter().copied().reduce(f64::max)? - values.iter().copied().reduce(f64::min)?,
        ),
        "median" => {
            let mut sorted = values.to_vec();
            sorted.sort_by(f64::total_cmp);
            let middle = sorted.len() / 2;
            Some(if sorted.len().is_multiple_of(2) {
                (sorted[middle - 1] + sorted[middle]) / 2.0
            } else {
                sorted[middle]
            })
        }
        _ => Some(values.iter().sum::<f64>() / values.len() as f64),
    }
}

fn derivative(samples: &[Observation]) -> Option<f64> {
    let threshold = recording_gap_threshold(samples);
    if samples
        .windows(2)
        .any(|pair| !is_recorded_pair(pair, threshold))
    {
        return None;
    }
    let first = samples.first()?;
    let last = samples.last()?;
    let seconds = (last.timestamp - first.timestamp).num_milliseconds() as f64 / 1_000.0;
    (seconds > 0.0).then_some((last.value - first.value) / seconds)
}

fn integral(samples: &[Observation], time_unit: Option<&str>) -> Option<f64> {
    if samples.len() < 2 {
        return None;
    }
    let divisor = match time_unit.unwrap_or("hours") {
        "seconds" => 1.0,
        "minutes" => 60.0,
        "days" => 86_400.0,
        _ => 3_600.0,
    };
    let threshold = recording_gap_threshold(samples);
    let areas = samples
        .windows(2)
        .filter(|pair| is_recorded_pair(pair, threshold))
        .map(|pair| {
            let seconds =
                (pair[1].timestamp - pair[0].timestamp).num_milliseconds() as f64 / 1_000.0;
            (pair[0].value + pair[1].value) * 0.5 * seconds / divisor
        })
        .collect::<Vec<_>>();
    (!areas.is_empty()).then(|| areas.into_iter().sum())
}

fn recording_gap_threshold(samples: &[Observation]) -> chrono::Duration {
    let mut intervals = samples
        .windows(2)
        .map(|pair| pair[1].timestamp - pair[0].timestamp)
        .filter(|interval| *interval > chrono::Duration::zero())
        .collect::<Vec<_>>();
    intervals.sort();
    if intervals.len() >= 2 {
        (intervals[(intervals.len() - 1) / 2] * 3).max(chrono::Duration::minutes(15))
    } else {
        chrono::Duration::minutes(15)
    }
}

fn is_recorded_pair(pair: &[Observation], threshold: chrono::Duration) -> bool {
    pair[1].timestamp > pair[0].timestamp && pair[1].timestamp - pair[0].timestamp <= threshold
}

fn statistics(mode: Option<&str>, samples: &[Observation]) -> Option<f64> {
    let values = samples
        .iter()
        .map(|sample| sample.value)
        .collect::<Vec<_>>();
    match mode.unwrap_or("mean") {
        "change" => Some(values.last()? - values.first()?),
        "count" => Some(values.len() as f64),
        "standard_deviation" => {
            let mean = aggregate(Some("mean"), &values)?;
            Some(
                (values
                    .iter()
                    .map(|value| (value - mean).powi(2))
                    .sum::<f64>()
                    / values.len() as f64)
                    .sqrt(),
            )
        }
        mode => aggregate(Some(mode), &values),
    }
}

fn moving_average(samples: &[Observation]) -> Option<f64> {
    Some(samples.iter().map(|sample| sample.value).sum::<f64>() / samples.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    fn definition(kind: HelperKind) -> (Uuid, HelperDefinition) {
        let source = Uuid::new_v4();
        (
            source,
            HelperDefinition {
                kind,
                source_capability_ids: vec![source],
                mode: None,
                lower: None,
                upper: None,
                window: 10,
                coefficients: vec![],
                options: vec![],
                timezone: None,
                output_capability_id: None,
                actuator_capability_id: None,
            },
        )
    }

    #[test]
    fn threshold_supports_above_below_and_range() {
        let (source, mut helper) = definition(HelperKind::Threshold);
        let current = HashMap::from([(source, CapabilityValue::Number(22.0))]);
        helper.lower = Some(20.0);
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Boolean(true))
        );
        helper.upper = Some(23.0);
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Boolean(true))
        );
        helper.lower = Some(22.5);
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Boolean(false))
        );
    }

    #[test]
    fn numeric_helpers_compute_real_series() {
        let now = Utc::now();
        let (source, mut helper) = definition(HelperKind::Derivative);
        let current = HashMap::from([(source, CapabilityValue::Number(8.0))]);
        let history = HashMap::from([(
            source,
            vec![
                Observation {
                    timestamp: now,
                    value: 2.0,
                },
                Observation {
                    timestamp: now + Duration::seconds(3),
                    value: 8.0,
                },
            ],
        )]);
        assert_eq!(
            evaluate(&helper, &current, &history),
            Some(CapabilityValue::Number(2.0))
        );
        helper.kind = HelperKind::Integral;
        helper.mode = Some("seconds".into());
        assert_eq!(
            evaluate(&helper, &current, &history),
            Some(CapabilityValue::Number(15.0))
        );
        helper.kind = HelperKind::Statistics;
        assert_eq!(
            evaluate(&helper, &current, &history),
            Some(CapabilityValue::Number(5.0))
        );
        helper.kind = HelperKind::Filter;
        assert_eq!(
            evaluate(&helper, &current, &history),
            Some(CapabilityValue::Number(5.0))
        );
        helper.kind = HelperKind::Trend;
        assert_eq!(
            evaluate(&helper, &current, &history),
            Some(CapabilityValue::Boolean(true))
        );
    }

    #[test]
    fn time_based_helpers_do_not_bridge_missing_recordings() {
        let start = Utc::now();
        let samples = vec![
            Observation {
                timestamp: start,
                value: 10.0,
            },
            Observation {
                timestamp: start + Duration::hours(1),
                value: 20.0,
            },
        ];

        assert_eq!(integral(&samples, Some("hours")), None);
        assert_eq!(derivative(&samples), None);
        assert_eq!(utility_meter(&samples), None);
        assert_eq!(history_stats(Some("time"), &samples), None);
    }

    #[test]
    fn helper_statistics_preserve_recorded_zeroes() {
        let start = Utc::now();
        let samples = vec![
            Observation {
                timestamp: start,
                value: 0.0,
            },
            Observation {
                timestamp: start + Duration::minutes(5),
                value: 0.0,
            },
        ];

        assert_eq!(statistics(Some("mean"), &samples), Some(0.0));
        assert_eq!(integral(&samples, Some("hours")), Some(0.0));
    }

    #[test]
    fn min_max_supports_all_structured_modes() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let current = HashMap::from([
            (a, CapabilityValue::Number(2.0)),
            (b, CapabilityValue::Number(8.0)),
        ]);
        let mut helper = HelperDefinition {
            kind: HelperKind::MinMax,
            source_capability_ids: vec![a, b],
            mode: Some("range".into()),
            lower: None,
            upper: None,
            window: 2,
            coefficients: vec![],
            options: vec![],
            timezone: None,
            output_capability_id: None,
            actuator_capability_id: None,
        };
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Number(6.0))
        );
        helper.mode = Some("mean".into());
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Number(5.0))
        );
    }

    #[test]
    fn advanced_helpers_are_deterministic_and_typed() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        let current = HashMap::from([
            (a, CapabilityValue::Number(20.0)),
            (b, CapabilityValue::Number(80.0)),
            (c, CapabilityValue::Number(5.0)),
        ]);
        let mut helper = HelperDefinition {
            kind: HelperKind::MoldIndicator,
            source_capability_ids: vec![a, b, c],
            mode: None,
            lower: None,
            upper: None,
            window: 10,
            coefficients: vec![0.7],
            options: vec![],
            timezone: None,
            output_capability_id: None,
            actuator_capability_id: None,
        };
        let risk = evaluate(&helper, &current, &HashMap::new())
            .and_then(|value| value.number())
            .unwrap();
        assert!((0.0..=100.0).contains(&risk));
        helper.kind = HelperKind::Compensation;
        helper.source_capability_ids = vec![a];
        helper.coefficients = vec![1.0, 2.0];
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Number(41.0))
        );
        helper.kind = HelperKind::Proximity;
        helper.source_capability_ids = vec![a, c];
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Number(5.0))
        );
    }

    #[test]
    fn calendar_helpers_use_the_configured_timezone() {
        let now = Utc
            .with_ymd_and_hms(2026, 8, 10, 7, 30, 0)
            .single()
            .unwrap();
        let (_, mut helper) = definition(HelperKind::TimesOfDay);
        helper.source_capability_ids.clear();
        helper.timezone = Some("Europe/London".into());
        helper.options = vec!["08:00".into(), "18:00".into()];
        assert_eq!(
            evaluate_at(&helper, &HashMap::new(), &HashMap::new(), now),
            Some(CapabilityValue::Boolean(true))
        );
        helper.kind = HelperKind::Workday;
        helper.options = vec![
            "mon".into(),
            "tue".into(),
            "wed".into(),
            "thu".into(),
            "fri".into(),
        ];
        assert_eq!(
            evaluate_at(&helper, &HashMap::new(), &HashMap::new(), now),
            Some(CapabilityValue::Boolean(true))
        );
        helper.kind = HelperKind::Holiday;
        helper.options = vec!["2026-08-10".into()];
        assert_eq!(
            evaluate_at(&helper, &HashMap::new(), &HashMap::new(), now),
            Some(CapabilityValue::Boolean(true))
        );
    }

    #[test]
    fn controllers_apply_hysteresis_and_timers_finish_once() {
        let measurement = Uuid::new_v4();
        let target = Uuid::new_v4();
        let output = Uuid::new_v4();
        let current = HashMap::from([
            (measurement, CapabilityValue::Number(19.0)),
            (target, CapabilityValue::Number(21.0)),
            (output, CapabilityValue::Boolean(false)),
        ]);
        let helper = HelperDefinition {
            kind: HelperKind::GenericThermostat,
            source_capability_ids: vec![measurement, target],
            mode: None,
            lower: Some(0.3),
            upper: Some(0.3),
            window: 2,
            coefficients: vec![],
            options: vec![],
            timezone: None,
            output_capability_id: Some(output),
            actuator_capability_id: Some(Uuid::new_v4()),
        };
        assert_eq!(
            evaluate(&helper, &current, &HashMap::new()),
            Some(CapabilityValue::Boolean(true))
        );
        assert_eq!(timer_step(1.0, 30.0), (0.0, true));
        assert_eq!(timer_step(0.0, 30.0), (30.0, false));
    }
}

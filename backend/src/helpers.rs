use std::collections::HashMap;

use chrono::{DateTime, Utc};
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
    }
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
    Some(
        samples
            .windows(2)
            .map(|pair| {
                let seconds =
                    (pair[1].timestamp - pair[0].timestamp).num_milliseconds() as f64 / 1_000.0;
                (pair[0].value + pair[1].value) * 0.5 * seconds / divisor
            })
            .sum(),
    )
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
    use chrono::Duration;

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
}

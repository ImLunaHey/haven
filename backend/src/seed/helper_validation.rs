use crate::domain::{
    CapabilityConstraints, HelperOptions, VirtualDeviceTemplate, valid_datetime_helper,
};

use super::empty_constraints;

pub fn valid_helper_options(template: VirtualDeviceTemplate, helper: &HelperOptions) -> bool {
    use VirtualDeviceTemplate::*;
    match template {
        InputNumber | Counter => valid_number(template, helper),
        InputDatetime => valid_datetime(helper),
        InputSelect => valid_select(helper),
        InputText => valid_text(helper),
        TimesOfDay => valid_times_of_day(helper),
        Workday => valid_workday(helper),
        Holiday => valid_holiday(helper),
        Random => valid_random(helper),
        GenericThermostat | GenericHygrostat => valid_controller(helper),
        Timer => valid_timer(helper),
        Alert => has_source_count(helper, 1),
        Threshold | MinMax | Derivative | Integral | Statistics | Filter | Trend | Group
        | MoldIndicator | Compensation | Bayesian | Proximity | UtilityMeter | HistoryStats
        | Template => valid_derived(template, helper),
        InputBoolean | InputButton => true,
        _ => helper_is_empty(helper),
    }
}

fn valid_number(template: VirtualDeviceTemplate, helper: &HelperOptions) -> bool {
    let minimum = helper.minimum.unwrap_or(0.0);
    let maximum = helper
        .maximum
        .unwrap_or(if template == VirtualDeviceTemplate::Counter {
            f64::MAX
        } else {
            100.0
        });
    let step = helper.step.unwrap_or(1.0);
    minimum.is_finite()
        && maximum.is_finite()
        && minimum < maximum
        && step.is_finite()
        && step > 0.0
        && helper
            .initial_number
            .is_none_or(|value| value.is_finite() && value >= minimum && value <= maximum)
        && helper.unit.as_ref().is_none_or(|unit| unit.len() <= 24)
}

fn valid_datetime(helper: &HelperOptions) -> bool {
    let constraints = CapabilityConstraints {
        has_date: helper.has_date.unwrap_or(true),
        has_time: helper.has_time.unwrap_or(true),
        ..empty_constraints()
    };
    (constraints.has_date || constraints.has_time)
        && helper
            .initial_text
            .as_ref()
            .is_none_or(|value| valid_datetime_helper(value, &constraints))
}

fn valid_select(helper: &HelperOptions) -> bool {
    helper.options.as_ref().is_none_or(|options| {
        !options.is_empty()
            && options.len() <= 100
            && options
                .iter()
                .all(|option| !option.is_empty() && option.len() <= 100)
            && options
                .iter()
                .enumerate()
                .all(|(index, option)| !options[..index].contains(option))
            && helper
                .initial_text
                .as_ref()
                .is_none_or(|initial| options.contains(initial))
    })
}

fn valid_text(helper: &HelperOptions) -> bool {
    let minimum = helper.minimum_length.unwrap_or(0);
    let maximum = helper.maximum_length.unwrap_or(100);
    minimum <= maximum
        && maximum <= 1024
        && helper
            .pattern
            .as_ref()
            .is_none_or(|pattern| pattern.len() <= 256 && regex::Regex::new(pattern).is_ok())
        && helper.initial_text.as_ref().is_none_or(|value| {
            let length = value.chars().count();
            length >= minimum && length <= maximum
        })
}

fn valid_times_of_day(helper: &HelperOptions) -> bool {
    let options = helper.options.as_deref().unwrap_or(&[]);
    options.len() == 2
        && options
            .iter()
            .all(|value| chrono::NaiveTime::parse_from_str(value, "%H:%M").is_ok())
        && valid_timezone(helper)
}

fn valid_workday(helper: &HelperOptions) -> bool {
    valid_timezone(helper)
        && helper.options.as_ref().is_none_or(|values| {
            values.len() <= 64
                && values.iter().all(|value| {
                    matches!(
                        value.to_ascii_lowercase().as_str(),
                        "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun"
                    ) || value.strip_prefix('!').is_some_and(valid_date)
                })
        })
}

fn valid_holiday(helper: &HelperOptions) -> bool {
    valid_timezone(helper)
        && helper.options.as_ref().is_some_and(|values| {
            !values.is_empty() && values.len() <= 366 && values.iter().all(|date| valid_date(date))
        })
}

fn valid_timezone(helper: &HelperOptions) -> bool {
    helper
        .timezone
        .as_deref()
        .unwrap_or("UTC")
        .parse::<chrono_tz::Tz>()
        .is_ok()
}

fn valid_date(value: &str) -> bool {
    chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

fn valid_random(helper: &HelperOptions) -> bool {
    let minimum = helper.lower.unwrap_or(0.0);
    let maximum = helper.upper.unwrap_or(100.0);
    minimum.is_finite() && maximum.is_finite() && minimum < maximum
}

fn valid_controller(helper: &HelperOptions) -> bool {
    has_source_count(helper, 1)
        && helper.actuator_capability_id.is_some()
        && helper.initial_number.is_none_or(f64::is_finite)
        && helper.lower.unwrap_or(0.3).is_finite()
        && helper.lower.unwrap_or(0.3) >= 0.0
        && helper.upper.unwrap_or(0.3).is_finite()
        && helper.upper.unwrap_or(0.3) >= 0.0
}

fn valid_timer(helper: &HelperOptions) -> bool {
    let duration = helper.initial_number.unwrap_or(300.0);
    duration.is_finite() && (1.0..=31_536_000.0).contains(&duration)
}

fn valid_derived(template: VirtualDeviceTemplate, helper: &HelperOptions) -> bool {
    let sources = helper.source_capability_ids.as_deref().unwrap_or_default();
    !sources.is_empty()
        && sources.len() <= 32
        && unique_sources(sources)
        && (2..=10_000).contains(&helper.window.unwrap_or(20))
        && helper.lower.is_none_or(f64::is_finite)
        && helper.upper.is_none_or(f64::is_finite)
        && helper.unit.as_ref().is_none_or(|unit| unit.len() <= 24)
        && valid_calculation_mode(template, helper.mode.as_deref())
        && helper
            .coefficients
            .as_ref()
            .is_none_or(|values| values.len() <= 32 && values.iter().all(|value| value.is_finite()))
        && valid_derived_cardinality(template, helper, sources.len())
}

fn unique_sources(sources: &[uuid::Uuid]) -> bool {
    sources
        .iter()
        .enumerate()
        .all(|(index, id)| !sources[..index].contains(id))
}

fn valid_derived_cardinality(
    template: VirtualDeviceTemplate,
    helper: &HelperOptions,
    source_count: usize,
) -> bool {
    use VirtualDeviceTemplate::*;
    match template {
        MoldIndicator => source_count == 3,
        Compensation | UtilityMeter | HistoryStats => source_count == 1,
        Bayesian => helper
            .coefficients
            .as_ref()
            .is_none_or(|weights| weights.len() == source_count),
        _ => true,
    }
}

fn valid_calculation_mode(template: VirtualDeviceTemplate, mode: Option<&str>) -> bool {
    use VirtualDeviceTemplate::*;
    let allowed: &[&str] = match template {
        MinMax => &["min", "max", "mean", "median", "sum", "range"],
        Integral => &["seconds", "minutes", "hours", "days"],
        Statistics => &[
            "min",
            "max",
            "mean",
            "median",
            "sum",
            "range",
            "change",
            "count",
            "standard_deviation",
        ],
        Group => &["any", "all"],
        HistoryStats => &["time", "count", "ratio"],
        Template => &["min", "max", "mean", "median", "sum", "range", "any", "all"],
        _ => &[],
    };
    mode.is_none_or(|value| allowed.contains(&value))
}

fn has_source_count(helper: &HelperOptions, expected: usize) -> bool {
    helper
        .source_capability_ids
        .as_ref()
        .is_some_and(|ids| ids.len() == expected)
}

fn helper_is_empty(helper: &HelperOptions) -> bool {
    serde_json::to_value(helper)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .is_some_and(|fields| fields.values().all(serde_json::Value::is_null))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_input_constraints() {
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputNumber,
            &HelperOptions {
                minimum: Some(10.0),
                maximum: Some(1.0),
                ..HelperOptions::default()
            }
        ));
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputSelect,
            &HelperOptions {
                options: Some(vec!["same".into(), "same".into()]),
                ..HelperOptions::default()
            }
        ));
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputText,
            &HelperOptions {
                pattern: Some("[".into()),
                ..HelperOptions::default()
            }
        ));
        assert!(!valid_helper_options(
            VirtualDeviceTemplate::InputDatetime,
            &HelperOptions {
                has_date: Some(false),
                has_time: Some(false),
                ..HelperOptions::default()
            }
        ));
    }

    #[test]
    fn accepts_a_well_formed_derived_helper() {
        assert!(valid_helper_options(
            VirtualDeviceTemplate::Statistics,
            &HelperOptions {
                source_capability_ids: Some(vec![uuid::Uuid::new_v4()]),
                mode: Some("mean".into()),
                window: Some(30),
                ..HelperOptions::default()
            }
        ));
    }
}

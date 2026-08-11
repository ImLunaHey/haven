use super::{
    Capability, CapabilityConstraints, CapabilityKind, CapabilityValue,
    lighting::valid_light_color, valid_button_configuration, valid_light_matrix,
    valid_lighting_effect,
};

pub(super) fn accepts(capability: &Capability, value: &CapabilityValue) -> bool {
    if !same_value_type(&capability.value, value) {
        return false;
    }
    match value {
        CapabilityValue::Number(number) if !number.is_finite() => false,
        CapabilityValue::Number(number) if percentage_kind(&capability.kind) => {
            (0.0..=100.0).contains(number)
        }
        CapabilityValue::Number(number) if capability.kind == CapabilityKind::ColorTemperature => {
            (153.0..=500.0).contains(number)
        }
        CapabilityValue::Number(number) if capability.kind == CapabilityKind::ColorHue => {
            (0.0..=360.0).contains(number)
        }
        CapabilityValue::Number(number)
            if matches!(
                capability.kind,
                CapabilityKind::ColorX | CapabilityKind::ColorY
            ) =>
        {
            (0.0..=1.0).contains(number)
        }
        CapabilityValue::Text(value) if !capability.options.is_empty() => {
            capability.options.iter().any(|option| option == value)
        }
        CapabilityValue::Number(number) if capability.constraints.is_some() => {
            valid_constrained_number(*number, capability.constraints.as_ref().expect("checked"))
        }
        CapabilityValue::Text(value) if capability.constraints.is_some() => {
            valid_constrained_text(value, capability.constraints.as_ref().expect("checked"))
        }
        CapabilityValue::TextList(values) => valid_text_list(values, &capability.options),
        CapabilityValue::LightColors(colors) => {
            !colors.is_empty()
                && colors.len() <= u16::MAX as usize
                && colors.iter().all(valid_light_color)
        }
        CapabilityValue::LightMatrix(matrix) => valid_light_matrix(matrix),
        CapabilityValue::LightingEffect(effect) => {
            valid_lighting_effect(effect)
                && (capability.options.is_empty()
                    || capability
                        .options
                        .iter()
                        .any(|option| option == effect.mode.as_str()))
        }
        CapabilityValue::ButtonConfiguration(configuration) => {
            valid_button_configuration(configuration)
        }
        _ => true,
    }
}

fn same_value_type(current: &CapabilityValue, value: &CapabilityValue) -> bool {
    matches!(
        (current, value),
        (CapabilityValue::Number(_), CapabilityValue::Number(_))
            | (CapabilityValue::Boolean(_), CapabilityValue::Boolean(_))
            | (CapabilityValue::Text(_), CapabilityValue::Text(_))
            | (CapabilityValue::TextList(_), CapabilityValue::TextList(_))
            | (
                CapabilityValue::LightColors(_),
                CapabilityValue::LightColors(_)
            )
            | (
                CapabilityValue::LightMatrix(_),
                CapabilityValue::LightMatrix(_)
            )
            | (
                CapabilityValue::LightingEffect(_),
                CapabilityValue::LightingEffect(_)
            )
            | (
                CapabilityValue::ButtonConfiguration(_),
                CapabilityValue::ButtonConfiguration(_)
            )
    )
}

fn percentage_kind(kind: &CapabilityKind) -> bool {
    matches!(
        kind,
        CapabilityKind::Brightness
            | CapabilityKind::InfraredBrightness
            | CapabilityKind::Battery
            | CapabilityKind::Humidity
            | CapabilityKind::CoverPosition
            | CapabilityKind::CoverTilt
            | CapabilityKind::ValvePosition
            | CapabilityKind::FanPercentage
            | CapabilityKind::TargetHumidity
            | CapabilityKind::ColorSaturation
            | CapabilityKind::MediaVolume
            | CapabilityKind::UpdateProgress
    )
}

fn valid_constrained_number(number: f64, constraints: &CapabilityConstraints) -> bool {
    constraints.minimum.is_none_or(|minimum| number >= minimum)
        && constraints.maximum.is_none_or(|maximum| number <= maximum)
        && constraints.step.is_none_or(|step| {
            let origin = constraints.minimum.unwrap_or(0.0);
            ((number - origin) / step - ((number - origin) / step).round()).abs() < 1e-7
        })
}

fn valid_constrained_text(value: &str, constraints: &CapabilityConstraints) -> bool {
    constraints
        .minimum_length
        .is_none_or(|minimum| value.chars().count() >= minimum)
        && constraints
            .maximum_length
            .is_none_or(|maximum| value.chars().count() <= maximum)
        && constraints.pattern.as_ref().is_none_or(|pattern| {
            regex::Regex::new(pattern).is_ok_and(|regex| regex.is_match(value))
        })
        && valid_datetime_helper(value, constraints)
}

fn valid_text_list(values: &[String], options: &[String]) -> bool {
    !values.is_empty()
        && values.len() <= 32
        && values
            .iter()
            .all(|value| value.len() <= 128 && (options.is_empty() || options.contains(value)))
        && values
            .iter()
            .enumerate()
            .all(|(index, value)| !values[..index].contains(value))
}

pub(crate) fn valid_datetime_helper(value: &str, constraints: &CapabilityConstraints) -> bool {
    match (constraints.has_date, constraints.has_time) {
        (false, false) => true,
        (true, false) => chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok(),
        (false, true) => chrono::NaiveTime::parse_from_str(value, "%H:%M").is_ok(),
        (true, true) => chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M").is_ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn capability(kind: CapabilityKind, value: CapabilityValue) -> Capability {
        Capability {
            id: Uuid::new_v4(),
            kind,
            name: "Test".into(),
            writable: true,
            unit: None,
            value,
            state_class: None,
            options: Vec::new(),
            constraints: None,
        }
    }

    #[test]
    fn rejects_wrong_types_and_out_of_range_percentages() {
        let capability = capability(CapabilityKind::CoverPosition, CapabilityValue::Number(50.0));
        assert!(accepts(&capability, &CapabilityValue::Number(100.0)));
        assert!(!accepts(&capability, &CapabilityValue::Number(101.0)));
        assert!(!accepts(&capability, &CapabilityValue::Boolean(true)));
    }

    #[test]
    fn validates_number_steps_and_text_patterns() {
        let mut number = capability(CapabilityKind::Count, CapabilityValue::Number(2.5));
        number.constraints = Some(CapabilityConstraints {
            minimum: Some(0.0),
            maximum: Some(10.0),
            step: Some(0.5),
            ..CapabilityConstraints::default()
        });
        assert!(accepts(&number, &CapabilityValue::Number(7.5)));
        assert!(!accepts(&number, &CapabilityValue::Number(7.2)));

        let mut text = capability(CapabilityKind::Text, CapabilityValue::Text("AB12".into()));
        text.constraints = Some(CapabilityConstraints {
            minimum_length: Some(4),
            maximum_length: Some(6),
            pattern: Some("^[A-Z]{2}[0-9]{2,4}$".into()),
            ..CapabilityConstraints::default()
        });
        assert!(accepts(&text, &CapabilityValue::Text("XY123".into())));
        assert!(!accepts(&text, &CapabilityValue::Text("xy123".into())));
    }

    #[test]
    fn text_lists_must_be_unique_and_known() {
        let mut capability = capability(
            CapabilityKind::VacuumAreas,
            CapabilityValue::TextList(vec!["Lounge".into()]),
        );
        capability.options = vec!["Lounge".into(), "Kitchen".into()];
        assert!(accepts(
            &capability,
            &CapabilityValue::TextList(vec!["Lounge".into(), "Kitchen".into()])
        ));
        assert!(!accepts(
            &capability,
            &CapabilityValue::TextList(vec!["Garage".into()])
        ));
    }

    #[test]
    fn button_configuration_is_validated_as_one_atomic_value() {
        let configuration = super::super::ButtonConfiguration {
            haptic_duration_ms: 80,
            backlight_on_color: super::super::LightColor {
                hue: 220.0,
                saturation: 70.0,
                brightness: 60.0,
                kelvin: 3_500,
            },
            backlight_off_color: super::super::LightColor {
                hue: 220.0,
                saturation: 35.0,
                brightness: 8.0,
                kelvin: 3_500,
            },
        };
        let capability = capability(
            CapabilityKind::ButtonConfiguration,
            CapabilityValue::ButtonConfiguration(configuration.clone()),
        );
        assert!(accepts(
            &capability,
            &CapabilityValue::ButtonConfiguration(configuration.clone())
        ));
        assert!(!accepts(
            &capability,
            &CapabilityValue::ButtonConfiguration(super::super::ButtonConfiguration {
                haptic_duration_ms: 501,
                ..configuration
            })
        ));
    }
}

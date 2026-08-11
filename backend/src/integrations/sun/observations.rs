use crate::{
    SunHorizonState, SunOverview,
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use chrono::{DateTime, Utc};

pub fn observations(sun: &SunOverview) -> Vec<ObservedCapability> {
    let mut values = vec![
        text(
            "State",
            CapabilityKind::SunState,
            match sun.state {
                SunHorizonState::AboveHorizon => "above_horizon",
                SunHorizonState::BelowHorizon => "below_horizon",
            },
            vec!["above_horizon".into(), "below_horizon".into()],
        ),
        number(
            "Elevation",
            CapabilityKind::SolarElevation,
            sun.elevation,
            "°",
        ),
        number("Azimuth", CapabilityKind::SolarAzimuth, sun.azimuth, "°"),
        boolean("Rising", CapabilityKind::SunRising, sun.rising),
    ];
    push_timestamp(
        &mut values,
        "Next dawn",
        CapabilityKind::NextDawn,
        sun.next_dawn,
    );
    push_timestamp(
        &mut values,
        "Next sunrise",
        CapabilityKind::NextSunrise,
        sun.next_sunrise,
    );
    push_timestamp(
        &mut values,
        "Next solar noon",
        CapabilityKind::NextSolarNoon,
        sun.next_noon,
    );
    push_timestamp(
        &mut values,
        "Next sunset",
        CapabilityKind::NextSunset,
        sun.next_sunset,
    );
    push_timestamp(
        &mut values,
        "Next dusk",
        CapabilityKind::NextDusk,
        sun.next_dusk,
    );
    push_timestamp(
        &mut values,
        "Next solar midnight",
        CapabilityKind::NextSolarMidnight,
        sun.next_midnight,
    );
    values
}

fn push_timestamp(
    values: &mut Vec<ObservedCapability>,
    name: &str,
    kind: CapabilityKind,
    value: Option<DateTime<Utc>>,
) {
    if let Some(value) = value {
        values.push(text(name, kind, &value.to_rfc3339(), Vec::new()));
    }
}

fn number(name: &str, kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
        writable: false,
        options: Vec::new(),
    }
}

fn boolean(name: &str, kind: CapabilityKind, value: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable: false,
        options: Vec::new(),
    }
}

fn text(name: &str, kind: CapabilityKind, value: &str, options: Vec<String>) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable: false,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishes_all_home_automation_solar_attributes() {
        let instant = "2024-06-21T12:00:00Z"
            .parse::<DateTime<Utc>>()
            .expect("valid instant");
        let overview = SunOverview {
            generated_at: instant,
            state: SunHorizonState::AboveHorizon,
            elevation: 61.9,
            azimuth: 180.2,
            rising: false,
            next_dawn: Some(instant),
            next_sunrise: Some(instant),
            next_noon: Some(instant),
            next_sunset: Some(instant),
            next_dusk: Some(instant),
            next_midnight: Some(instant),
        };

        let values = observations(&overview);
        assert_eq!(values.len(), 10);
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::SolarElevation
                && value.value == CapabilityValue::Number(61.9)
        }));
        assert!(values.iter().any(|value| {
            value.kind == CapabilityKind::NextSolarMidnight
                && matches!(value.value, CapabilityValue::Text(_))
        }));
    }
}

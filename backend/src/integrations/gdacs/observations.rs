use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::{ALERT_LEVELS, EVENT_TYPES, Feature, event_type_name, parse_time};

pub(super) fn build(
    events: &[&Feature],
    minimum_alert_level: &str,
    priority: Option<&Feature>,
) -> Vec<ObservedCapability> {
    let mut observations = base(events, minimum_alert_level);
    if let Some(feature) = priority {
        push_priority_identity(&mut observations, feature);
        push_priority_details(&mut observations, feature);
    }
    observations
}

fn base(events: &[&Feature], minimum_alert_level: &str) -> Vec<ObservedCapability> {
    let mut observations = vec![
        boolean("Feed connected", CapabilityKind::Connectivity, true),
        count("Matching current alerts", events.len()),
        enumeration("Minimum alert level", minimum_alert_level, &ALERT_LEVELS),
    ];
    for level in ALERT_LEVELS {
        observations.push(count(
            &format!("{} alerts", title(level)),
            events
                .iter()
                .filter(|event| {
                    event
                        .properties
                        .alertlevel
                        .as_deref()
                        .is_some_and(|value| value.eq_ignore_ascii_case(level))
                })
                .count(),
        ));
    }
    for (code, name) in EVENT_TYPES {
        observations.push(count(
            &format!("{} alerts", title(name)),
            events
                .iter()
                .filter(|event| event.properties.eventtype.as_deref() == Some(code))
                .count(),
        ));
    }
    observations
}

fn push_priority_identity(observations: &mut Vec<ObservedCapability>, feature: &Feature) {
    let properties = &feature.properties;
    if let Some(level) = properties
        .alertlevel
        .as_deref()
        .and_then(normalise_alert_level)
    {
        observations.push(enumeration("Priority alert level", level, &ALERT_LEVELS));
    }
    if let Some(kind) = properties.eventtype.as_deref().and_then(event_type_name) {
        let options = EVENT_TYPES.map(|(_, name)| name);
        observations.push(enumeration("Priority event type", kind, &options));
    }
    if let Some(name) = trimmed(properties.name.as_deref()) {
        observations.push(text("Priority alert", CapabilityKind::Text, name));
    }
    if let Some(country) = trimmed(properties.country.as_deref()) {
        observations.push(text("Priority country", CapabilityKind::Location, country));
    }
}

fn push_priority_details(observations: &mut Vec<ObservedCapability>, feature: &Feature) {
    let properties = &feature.properties;
    if let Some(severity) = properties.severitydata.as_ref() {
        let unit = trimmed(severity.severityunit.as_deref());
        let value = severity
            .severity
            .filter(|value| value.is_finite() && (*value != 0.0 || unit.is_some()));
        if let Some(value) = value {
            observations.push(number(
                "Priority severity",
                CapabilityKind::Raw,
                value,
                unit.as_deref(),
            ));
        }
        if let Some(detail) = trimmed(severity.severitytext.as_deref())
            && !detail.eq_ignore_ascii_case("magnitude 0")
        {
            observations.push(text(
                "Priority severity detail",
                CapabilityKind::Text,
                detail,
            ));
        }
    }
    push_time(
        observations,
        "Priority started",
        properties.fromdate.as_deref(),
    );
    push_time(observations, "Priority ends", properties.todate.as_deref());
    push_time(
        observations,
        "Priority updated",
        properties.datemodified.as_deref(),
    );
    if let Some((longitude, latitude)) = bbox_center(&feature.bbox) {
        observations.push(number(
            "Priority longitude",
            CapabilityKind::Longitude,
            longitude,
            Some("°"),
        ));
        observations.push(number(
            "Priority latitude",
            CapabilityKind::Latitude,
            latitude,
            Some("°"),
        ));
    }
}

fn push_time(observations: &mut Vec<ObservedCapability>, name: &str, value: Option<&str>) {
    if let Some(value) = value.and_then(parse_time) {
        observations.push(text(name, CapabilityKind::Timestamp, value.to_rfc3339()));
    }
}

fn bbox_center(bbox: &[f64]) -> Option<(f64, f64)> {
    if bbox.len() < 4 || !bbox.len().is_multiple_of(2) {
        return None;
    }
    let dimensions = bbox.len() / 2;
    let (west, south, east, north) = (bbox[0], bbox[1], bbox[dimensions], bbox[dimensions + 1]);
    let (longitude, latitude) = ((west + east) / 2.0, (south + north) / 2.0);
    (west.is_finite()
        && south.is_finite()
        && east.is_finite()
        && north.is_finite()
        && (-180.0..=180.0).contains(&longitude)
        && (-90.0..=90.0).contains(&latitude))
    .then_some((longitude, latitude))
}

fn normalise_alert_level(value: &str) -> Option<&'static str> {
    ALERT_LEVELS
        .iter()
        .copied()
        .find(|level| value.eq_ignore_ascii_case(level))
}

fn trimmed(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn title(value: &str) -> String {
    value
        .split('_')
        .map(|word| {
            let mut characters = word.chars();
            characters.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + characters.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn count(name: &str, value: usize) -> ObservedCapability {
    number(name, CapabilityKind::Count, value as f64, None)
}

fn number(name: &str, kind: CapabilityKind, value: f64, unit: Option<&str>) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable: false,
        options: vec![],
    }
}

fn boolean(name: &str, kind: CapabilityKind, value: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable: false,
        options: vec![],
    }
}

fn text(name: &str, kind: CapabilityKind, value: String) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Text(value),
        unit: None,
        writable: false,
        options: vec![],
    }
}

fn enumeration(name: &str, value: &str, options: &[&str]) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind: CapabilityKind::Enumeration,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable: false,
        options: options.iter().map(|option| (*option).into()).collect(),
    }
}

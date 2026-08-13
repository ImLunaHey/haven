use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use std::cmp::Reverse;

use crate::{AppState, Device, WorldEvent, WorldOverview, domain::CapabilityValue};

pub(crate) async fn world(State(state): State<AppState>) -> Json<WorldOverview> {
    let home = state.home.read().await;
    let mut events = home
        .services
        .iter()
        .filter_map(event_from_service)
        .collect::<Vec<_>>();
    events.sort_by_key(|event| Reverse(event.updated_at));
    Json(WorldOverview {
        generated_at: Utc::now(),
        events,
        transport: state.tfl_overview.read().await.clone(),
        rail: state.rail_overviews.read().await.clone(),
    })
}

fn event_from_service(service: &Device) -> Option<WorldEvent> {
    match service.metadata.integration.as_deref()? {
        "gdacs" => gdacs_event(service),
        "usgs_earthquakes" => usgs_event(service),
        _ => None,
    }
}

fn gdacs_event(service: &Device) -> Option<WorldEvent> {
    let title = text(service, "Priority alert")?;
    let latitude = number(service, "Priority latitude")?;
    let longitude = number(service, "Priority longitude")?;
    valid_coordinates(latitude, longitude).then(|| WorldEvent {
        id: format!("gdacs:{}", slug(title)),
        kind: text(service, "Priority event type")
            .unwrap_or("Global disaster alert")
            .into(),
        title: title.into(),
        detail: match text(service, "Priority country") {
            Some(country) => format!("GDACS alert in {country}"),
            None => "GDACS global disaster alert".into(),
        },
        severity: text(service, "Priority alert level")
            .unwrap_or("unknown")
            .to_ascii_lowercase(),
        latitude,
        longitude,
        updated_at: timestamp(service, "Priority last updated")
            .or(service.metadata.last_seen)
            .unwrap_or_else(Utc::now),
    })
}

fn usgs_event(service: &Device) -> Option<WorldEvent> {
    let latitude = number(service, "Latest latitude")?;
    let longitude = number(service, "Latest longitude")?;
    let location = text(service, "Latest location").unwrap_or("Unknown location");
    let magnitude = number(service, "Latest magnitude");
    valid_coordinates(latitude, longitude).then(|| WorldEvent {
        id: format!("usgs:{}", slug(location)),
        kind: "Earthquake".into(),
        title: magnitude.map_or_else(
            || format!("Earthquake near {location}"),
            |value| format!("M{value:.1} earthquake near {location}"),
        ),
        detail: "Latest earthquake reported by the USGS past-day feed".into(),
        severity: magnitude
            .map_or("unknown", |value| {
                if value >= 6.0 {
                    "red"
                } else if value >= 4.0 {
                    "orange"
                } else {
                    "green"
                }
            })
            .into(),
        latitude,
        longitude,
        updated_at: timestamp(service, "Latest event time")
            .or(service.metadata.last_seen)
            .unwrap_or_else(Utc::now),
    })
}

fn capability<'a>(service: &'a Device, name: &str) -> Option<&'a CapabilityValue> {
    service
        .capabilities
        .iter()
        .find(|capability| capability.name == name)
        .map(|capability| &capability.value)
}

fn text<'a>(service: &'a Device, name: &str) -> Option<&'a str> {
    match capability(service, name)? {
        CapabilityValue::Text(value) if !value.trim().is_empty() => Some(value),
        _ => None,
    }
}

fn number(service: &Device, name: &str) -> Option<f64> {
    match capability(service, name)? {
        CapabilityValue::Number(value) if value.is_finite() => Some(*value),
        _ => None,
    }
}

fn timestamp(service: &Device, name: &str) -> Option<DateTime<Utc>> {
    text(service, name)
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc))
}

fn valid_coordinates(latitude: f64, longitude: f64) -> bool {
    (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude)
}

fn slug(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .take(80)
        .collect()
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::domain::{Capability, CapabilityKind, DeviceMetadata};

    fn service(integration: &str, values: &[(&str, CapabilityValue)]) -> Device {
        Device {
            id: Uuid::new_v4(),
            room_id: None,
            name: integration.into(),
            available: true,
            capabilities: values
                .iter()
                .map(|(name, value)| Capability {
                    id: Uuid::new_v4(),
                    kind: CapabilityKind::Raw,
                    name: (*name).into(),
                    writable: false,
                    unit: None,
                    value: value.clone(),
                    state_class: None,
                    options: vec![],
                    constraints: None,
                })
                .collect(),
            metadata: DeviceMetadata {
                integration: Some(integration.into()),
                ..DeviceMetadata::default()
            },
        }
    }

    #[test]
    fn presents_usgs_coordinates_as_an_earthquake_event() {
        let service = service(
            "usgs_earthquakes",
            &[
                ("Latest latitude", CapabilityValue::Number(35.1)),
                ("Latest longitude", CapabilityValue::Number(140.2)),
                ("Latest magnitude", CapabilityValue::Number(5.2)),
                ("Latest location", CapabilityValue::Text("Honshu".into())),
            ],
        );
        let event = event_from_service(&service).unwrap();
        assert_eq!(event.kind, "Earthquake");
        assert_eq!(event.severity, "orange");
        assert_eq!(event.latitude, 35.1);
    }

    #[test]
    fn rejects_invalid_coordinates() {
        let service = service(
            "usgs_earthquakes",
            &[
                ("Latest latitude", CapabilityValue::Number(200.0)),
                ("Latest longitude", CapabilityValue::Number(140.2)),
            ],
        );
        assert!(event_from_service(&service).is_none());
    }
}

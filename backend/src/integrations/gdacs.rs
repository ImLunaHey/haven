use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Deserialize;

use crate::integrations::ObservedCapability;

mod observations;

const CURRENT_EVENTS_ENDPOINT: &str =
    "https://www.gdacs.org/gdacsapi/api/Events/geteventlist/events4app";
const MAX_RESPONSE_BYTES: usize = 4 * 1_048_576;
pub(super) const ALERT_LEVELS: [&str; 3] = ["green", "orange", "red"];
pub(super) const EVENT_TYPES: [(&str, &str); 6] = [
    ("EQ", "earthquake"),
    ("TC", "tropical_cyclone"),
    ("FL", "flood"),
    ("VO", "volcano"),
    ("WF", "wildfire"),
    ("DR", "drought"),
];

#[derive(Debug, Deserialize)]
struct Feed {
    #[serde(rename = "type")]
    feed_type: String,
    features: Vec<Feature>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Feature {
    #[serde(default)]
    pub(super) bbox: Vec<f64>,
    pub(super) properties: Properties,
}

#[derive(Debug, Deserialize)]
pub(super) struct Properties {
    pub(super) eventtype: Option<String>,
    pub(super) name: Option<String>,
    pub(super) alertlevel: Option<String>,
    iscurrent: Option<Boolish>,
    pub(super) country: Option<String>,
    pub(super) fromdate: Option<String>,
    pub(super) todate: Option<String>,
    pub(super) datemodified: Option<String>,
    pub(super) severitydata: Option<Severity>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Boolish {
    Boolean(bool),
    Text(String),
}

impl Boolish {
    fn is_true(&self) -> bool {
        match self {
            Self::Boolean(value) => *value,
            Self::Text(value) => value.eq_ignore_ascii_case("true"),
        }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Severity {
    pub(super) severity: Option<f64>,
    pub(super) severitytext: Option<String>,
    pub(super) severityunit: Option<String>,
}

pub async fn fetch(
    client: &reqwest::Client,
    minimum_alert_level: &str,
) -> Result<Vec<ObservedCapability>> {
    fetch_from(client, CURRENT_EVENTS_ENDPOINT, minimum_alert_level).await
}

async fn fetch_from(
    client: &reqwest::Client,
    endpoint: &str,
    minimum_alert_level: &str,
) -> Result<Vec<ObservedCapability>> {
    let response = client
        .get(endpoint)
        .send()
        .await
        .context("GDACS current-events request failed")?
        .error_for_status()
        .context("GDACS current-events API returned an error response")?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        bail!("GDACS response exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    let bytes = response
        .bytes()
        .await
        .context("could not read GDACS response")?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        bail!("GDACS response exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    parse(&bytes, minimum_alert_level)
}

fn parse(bytes: &[u8], minimum_alert_level: &str) -> Result<Vec<ObservedCapability>> {
    let minimum_rank = alert_rank(minimum_alert_level).context("invalid minimum alert level")?;
    let feed: Feed = serde_json::from_slice(bytes).context("invalid GDACS GeoJSON response")?;
    ensure!(
        feed.feed_type == "FeatureCollection",
        "GDACS response was not a FeatureCollection"
    );
    let events = feed
        .features
        .iter()
        .filter(|feature| current_known_event(feature, minimum_rank))
        .collect::<Vec<_>>();
    let priority = events.iter().copied().max_by_key(|feature| {
        let properties = &feature.properties;
        (
            properties
                .alertlevel
                .as_deref()
                .and_then(alert_rank)
                .unwrap_or(0),
            properties
                .datemodified
                .as_deref()
                .and_then(parse_time)
                .map(|time| time.timestamp())
                .unwrap_or(i64::MIN),
        )
    });

    Ok(observations::build(&events, minimum_alert_level, priority))
}

fn current_known_event(feature: &Feature, minimum_rank: u8) -> bool {
    let properties = &feature.properties;
    properties.iscurrent.as_ref().is_some_and(Boolish::is_true)
        && properties
            .eventtype
            .as_deref()
            .and_then(event_type_name)
            .is_some()
        && properties
            .alertlevel
            .as_deref()
            .and_then(alert_rank)
            .is_some_and(|rank| rank >= minimum_rank)
}

pub(super) fn parse_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .ok()
        .or_else(|| {
            NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f")
                .map(|value| value.and_utc())
                .ok()
        })
}

fn alert_rank(value: &str) -> Option<u8> {
    match value.to_ascii_lowercase().as_str() {
        "green" => Some(1),
        "orange" => Some(2),
        "red" => Some(3),
        _ => None,
    }
}

pub(super) fn event_type_name(code: &str) -> Option<&'static str> {
    EVENT_TYPES
        .iter()
        .find_map(|(candidate, name)| (*candidate == code).then_some(*name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::CapabilityValue;

    const SAMPLE: &str = r#"{
      "type":"FeatureCollection",
      "features":[
        {"type":"Feature","bbox":[10.0,20.0,14.0,24.0],"properties":{"eventtype":"FL","name":"Severe flood","alertlevel":"Red","iscurrent":"true","country":"Exampleland","fromdate":"2026-08-10T10:00:00","todate":"2026-08-14T10:00:00","datemodified":"2026-08-13T12:00:00","severitydata":{"severity":4.2,"severitytext":"Very severe flood","severityunit":"score"}}},
        {"type":"Feature","bbox":[30.0,40.0,30.0,40.0],"properties":{"eventtype":"TC","name":"Cyclone Example","alertlevel":"Orange","iscurrent":true,"country":"Ocean","fromdate":"2026-08-11T10:00:00Z","todate":"2026-08-15T10:00:00Z","datemodified":"2026-08-13T13:00:00Z","severitydata":{"severity":120.0,"severitytext":"Maximum wind 120 km/h","severityunit":"km/h"}}},
        {"type":"Feature","bbox":[1.0,2.0,1.0,2.0],"properties":{"eventtype":"WF","name":"Small fire","alertlevel":"Green","iscurrent":"true","country":"Elsewhere","datemodified":"2026-08-13T14:00:00"}},
        {"type":"Feature","bbox":[1.0,2.0,1.0,2.0],"properties":{"eventtype":"EQ","name":"Old earthquake","alertlevel":"Red","iscurrent":"false","country":"Elsewhere","datemodified":"2026-08-13T15:00:00"}}
      ]
    }"#;

    #[test]
    fn filters_current_alerts_and_selects_the_highest_priority_event() {
        let observations = parse(SAMPLE.as_bytes(), "orange").unwrap();
        assert_eq!(
            value(&observations, "Matching current alerts"),
            &CapabilityValue::Number(2.0)
        );
        assert_eq!(
            value(&observations, "Red alerts"),
            &CapabilityValue::Number(1.0)
        );
        assert_eq!(
            value(&observations, "Tropical Cyclone alerts"),
            &CapabilityValue::Number(1.0)
        );
        assert_eq!(
            value(&observations, "Priority alert level"),
            &CapabilityValue::Text("red".into())
        );
        assert_eq!(
            value(&observations, "Priority alert"),
            &CapabilityValue::Text("Severe flood".into())
        );
        assert_eq!(
            value(&observations, "Priority longitude"),
            &CapabilityValue::Number(12.0)
        );
        assert_eq!(
            value(&observations, "Priority latitude"),
            &CapabilityValue::Number(22.0)
        );
    }

    #[test]
    fn green_threshold_includes_every_current_known_hazard() {
        let observations = parse(SAMPLE.as_bytes(), "green").unwrap();
        assert_eq!(
            value(&observations, "Matching current alerts"),
            &CapabilityValue::Number(3.0)
        );
        assert_eq!(
            value(&observations, "Wildfire alerts"),
            &CapabilityValue::Number(1.0)
        );
    }

    #[test]
    fn omits_provider_placeholder_severity() {
        let payload = br#"{"type":"FeatureCollection","features":[{"type":"Feature","bbox":[1,2,1,2],"properties":{"eventtype":"FL","name":"Flood","alertlevel":"Orange","iscurrent":"true","severitydata":{"severity":0,"severitytext":"Magnitude 0","severityunit":""}}}]}"#;
        let observations = parse(payload, "orange").unwrap();
        assert!(observations.iter().all(|observation| {
            !matches!(
                observation.name.as_deref(),
                Some("Priority severity" | "Priority severity detail")
            )
        }));
    }

    #[test]
    fn rejects_invalid_geojson_and_alert_thresholds() {
        assert!(parse(br#"{"type":"Point","features":[]}"#, "orange").is_err());
        assert!(parse(SAMPLE.as_bytes(), "blue").is_err());
    }

    #[tokio::test]
    async fn fetch_executes_a_real_bounded_http_exchange() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 2_048];
            let length = stream.read(&mut request).await.unwrap();
            assert!(
                String::from_utf8_lossy(&request[..length]).starts_with("GET /events HTTP/1.1")
            );
            stream.write_all(format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/geo+json\r\nContent-Length: {}\r\n\r\n{SAMPLE}",
                SAMPLE.len()
            ).as_bytes()).await.unwrap();
        });

        let observations = fetch_from(
            &reqwest::Client::new(),
            &format!("http://{address}/events"),
            "orange",
        )
        .await
        .unwrap();
        assert_eq!(
            value(&observations, "Matching current alerts"),
            &CapabilityValue::Number(2.0)
        );
        server.await.unwrap();
    }

    fn value<'a>(observations: &'a [ObservedCapability], name: &str) -> &'a CapabilityValue {
        &observations
            .iter()
            .find(|observation| observation.name.as_deref() == Some(name))
            .unwrap()
            .value
    }
}

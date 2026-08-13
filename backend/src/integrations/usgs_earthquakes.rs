use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const PAST_DAY_FEED: &str =
    "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_day.geojson";
const MAX_RESPONSE_BYTES: usize = 4 * 1_048_576;

#[derive(Debug, Deserialize)]
struct Feed {
    metadata: Metadata,
    features: Vec<Feature>,
}

#[derive(Debug, Deserialize)]
struct Metadata {
    generated: i64,
}

#[derive(Debug, Deserialize)]
struct Feature {
    properties: Properties,
    geometry: Option<Geometry>,
}

#[derive(Debug, Deserialize)]
struct Properties {
    mag: Option<f64>,
    place: Option<String>,
    time: Option<i64>,
    alert: Option<String>,
    tsunami: Option<u8>,
    #[serde(rename = "type")]
    event_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Geometry {
    coordinates: Vec<f64>,
}

pub async fn fetch(client: &reqwest::Client) -> Result<Vec<ObservedCapability>> {
    fetch_from(client, PAST_DAY_FEED).await
}

async fn fetch_from(client: &reqwest::Client, endpoint: &str) -> Result<Vec<ObservedCapability>> {
    let response = client
        .get(endpoint)
        .send()
        .await
        .context("USGS earthquake feed request failed")?
        .error_for_status()
        .context("USGS earthquake feed returned an error response")?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        bail!("USGS earthquake feed exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    let bytes = response
        .bytes()
        .await
        .context("could not read USGS earthquake feed")?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        bail!("USGS earthquake feed exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    parse(&bytes)
}

fn parse(bytes: &[u8]) -> Result<Vec<ObservedCapability>> {
    let feed: Feed = serde_json::from_slice(bytes).context("invalid USGS GeoJSON response")?;
    let generated = timestamp(feed.metadata.generated).context("invalid USGS generated time")?;
    let earthquakes = feed
        .features
        .iter()
        .filter(|feature| {
            feature
                .properties
                .event_type
                .as_deref()
                .is_some_and(|kind| kind.eq_ignore_ascii_case("earthquake"))
        })
        .collect::<Vec<_>>();

    let latest = earthquakes
        .iter()
        .filter_map(|feature| feature.properties.time.map(|time| (time, *feature)))
        .max_by_key(|(time, _)| *time)
        .map(|(_, feature)| feature);
    let strongest = earthquakes
        .iter()
        .filter_map(|feature| finite(feature.properties.mag).map(|mag| (mag, *feature)))
        .max_by(|(left, _), (right, _)| left.total_cmp(right))
        .map(|(_, feature)| feature);

    let mut observations = vec![
        boolean("Feed connected", CapabilityKind::Connectivity, true),
        number(
            "Earthquakes in the past day",
            CapabilityKind::Count,
            earthquakes.len() as f64,
            None,
        ),
        text(
            "Feed generated",
            CapabilityKind::Timestamp,
            generated.to_rfc3339(),
        ),
    ];
    if let Some(feature) = strongest {
        push_event(&mut observations, "Strongest", feature, false)?;
    }
    if let Some(feature) = latest {
        push_event(&mut observations, "Latest", feature, true)?;
    }
    Ok(observations)
}

fn push_event(
    observations: &mut Vec<ObservedCapability>,
    prefix: &str,
    feature: &Feature,
    include_details: bool,
) -> Result<()> {
    push_event_identity(observations, prefix, feature);
    if include_details {
        push_event_details(observations, feature)?;
    }
    Ok(())
}

fn push_event_identity(
    observations: &mut Vec<ObservedCapability>,
    prefix: &str,
    feature: &Feature,
) {
    if let Some(magnitude) = finite(feature.properties.mag) {
        observations.push(number(
            &format!("{prefix} magnitude"),
            CapabilityKind::Raw,
            magnitude,
            Some("M"),
        ));
    }
    if let Some(place) = feature
        .properties
        .place
        .as_deref()
        .filter(|place| !place.trim().is_empty())
    {
        observations.push(text(
            &format!("{prefix} location"),
            CapabilityKind::Location,
            place.trim().to_owned(),
        ));
    }
}

fn push_event_details(observations: &mut Vec<ObservedCapability>, feature: &Feature) -> Result<()> {
    if let Some(time) = feature.properties.time {
        observations.push(text(
            "Latest event time",
            CapabilityKind::Timestamp,
            timestamp(time)
                .context("invalid USGS event time")?
                .to_rfc3339(),
        ));
    }
    if let Some(coordinates) = feature
        .geometry
        .as_ref()
        .map(|geometry| &geometry.coordinates)
        && coordinates.len() >= 3
    {
        if let Some(longitude) = finite(coordinates.first().copied())
            && (-180.0..=180.0).contains(&longitude)
        {
            observations.push(number(
                "Latest longitude",
                CapabilityKind::Longitude,
                longitude,
                Some("°"),
            ));
        }
        if let Some(latitude) = finite(coordinates.get(1).copied())
            && (-90.0..=90.0).contains(&latitude)
        {
            observations.push(number(
                "Latest latitude",
                CapabilityKind::Latitude,
                latitude,
                Some("°"),
            ));
        }
        if let Some(depth) = finite(coordinates.get(2).copied()) {
            observations.push(number(
                "Latest depth",
                CapabilityKind::Distance,
                depth,
                Some("km"),
            ));
        }
    }
    observations.push(boolean(
        "Latest tsunami flag",
        CapabilityKind::GenericBoolean,
        feature.properties.tsunami == Some(1),
    ));
    observations.push(enumeration(
        "Latest alert level",
        feature.properties.alert.as_deref().unwrap_or("none"),
        &["none", "green", "yellow", "orange", "red"],
    ));
    Ok(())
}

fn timestamp(milliseconds: i64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp_millis(milliseconds)
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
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

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "metadata":{"generated":1723550400000,"count":3,"status":200},
      "features":[
        {"properties":{"mag":2.1,"place":"Older place","time":1723540000000,"alert":null,"tsunami":0,"type":"earthquake"},"geometry":{"coordinates":[-122.2,38.1,8.4]}},
        {"properties":{"mag":4.7,"place":"Strong place","time":1723545000000,"alert":"yellow","tsunami":0,"type":"earthquake"},"geometry":{"coordinates":[-123.2,39.1,10.4]}},
        {"properties":{"mag":3.2,"place":"Latest place","time":1723549000000,"alert":"green","tsunami":1,"type":"earthquake"},"geometry":{"coordinates":[140.2,35.1,20.5]}},
        {"properties":{"mag":1.2,"place":"Quarry","time":1723549900000,"alert":null,"tsunami":0,"type":"quarry blast"},"geometry":{"coordinates":[1.0,2.0,3.0]}}
      ]
    }"#;

    #[test]
    fn maps_official_geojson_and_excludes_non_earthquakes() {
        let observations = parse(SAMPLE.as_bytes()).unwrap();
        assert_eq!(
            value(&observations, "Earthquakes in the past day"),
            &CapabilityValue::Number(3.0)
        );
        assert_eq!(
            value(&observations, "Strongest magnitude"),
            &CapabilityValue::Number(4.7)
        );
        assert_eq!(
            value(&observations, "Strongest location"),
            &CapabilityValue::Text("Strong place".into())
        );
        assert_eq!(
            value(&observations, "Latest location"),
            &CapabilityValue::Text("Latest place".into())
        );
        assert_eq!(
            value(&observations, "Latest tsunami flag"),
            &CapabilityValue::Boolean(true)
        );
        assert_eq!(
            value(&observations, "Latest latitude"),
            &CapabilityValue::Number(35.1)
        );
    }

    #[test]
    fn rejects_invalid_feed_timestamps_and_json() {
        assert!(parse(br#"{"metadata":{"generated":9223372036854775807},"features":[]}"#).is_err());
        assert!(parse(b"not-json").is_err());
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
            assert!(String::from_utf8_lossy(&request[..length]).starts_with("GET /feed HTTP/1.1"));
            stream.write_all(format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/geo+json\r\nContent-Length: {}\r\n\r\n{SAMPLE}",
                SAMPLE.len()
            ).as_bytes()).await.unwrap();
        });

        let observations = fetch_from(&reqwest::Client::new(), &format!("http://{address}/feed"))
            .await
            .unwrap();
        assert_eq!(
            value(&observations, "Earthquakes in the past day"),
            &CapabilityValue::Number(3.0)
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

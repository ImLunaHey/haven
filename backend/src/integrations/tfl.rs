use std::collections::HashMap;

use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, Utc};
use futures::future::try_join_all;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{TflLineStatus, TflOverview, TflRoutePoint, TflStopPrediction, TflVehicle};

mod routes;

use routes::{StopIndexes, line_routes, stop_indexes};

const API_ROOT: &str = "https://api.tfl.gov.uk";
const MAX_RESPONSE_BYTES: usize = 8 * 1_048_576;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLine {
    id: String,
    name: String,
    #[serde(default)]
    line_statuses: Vec<RawLineStatus>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLineStatus {
    status_severity: i32,
    status_severity_description: String,
    reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawArrival {
    vehicle_id: String,
    line_id: String,
    station_name: String,
    naptan_id: String,
    #[serde(default)]
    destination_name: String,
    time_to_station: i64,
    #[serde(default)]
    current_location: String,
    expected_arrival: Option<DateTime<Utc>>,
    #[serde(default)]
    platform_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRouteSequence {
    #[serde(default)]
    stop_point_sequences: Vec<RawStopSequence>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStopSequence {
    #[serde(default)]
    stop_point: Vec<RawStop>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawStop {
    id: String,
    name: String,
    lat: f64,
    lon: f64,
}

pub async fn fetch(
    client: &reqwest::Client,
    line_ids: &[String],
    app_key: &str,
) -> Result<TflOverview> {
    fetch_from(client, API_ROOT, line_ids, app_key).await
}

async fn fetch_from(
    client: &reqwest::Client,
    api_root: &str,
    line_ids: &[String],
    app_key: &str,
) -> Result<TflOverview> {
    let joined = line_ids.join(",");
    let status_url = format!("{api_root}/Line/{joined}/Status");
    let arrivals_url = format!("{api_root}/Line/{joined}/Arrivals");
    let (lines, arrivals): (Vec<RawLine>, Vec<RawArrival>) = tokio::try_join!(
        get_json(client, &status_url, app_key),
        get_json(client, &arrivals_url, app_key),
    )?;
    let sequences = try_join_all(line_ids.iter().map(|line| async move {
        let url = format!("{api_root}/Line/{line}/Route/Sequence/all");
        let sequence: RawRouteSequence = get_json(client, &url, app_key).await?;
        Ok::<_, anyhow::Error>((line.clone(), sequence))
    }))
    .await?;
    assemble(lines, arrivals, sequences, Utc::now())
}

async fn get_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
    app_key: &str,
) -> Result<T> {
    let mut request = client.get(url);
    if !app_key.trim().is_empty() {
        request = request.query(&[("app_key", app_key.trim())]);
    }
    let response = request
        .send()
        .await
        .context("TfL API request failed")?
        .error_for_status()
        .context("TfL API returned an error response")?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        bail!("TfL API response exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    let bytes = response
        .bytes()
        .await
        .context("could not read TfL API response")?;
    ensure!(
        bytes.len() <= MAX_RESPONSE_BYTES,
        "TfL API response exceeded {MAX_RESPONSE_BYTES} bytes"
    );
    serde_json::from_slice(&bytes).context("invalid TfL API response")
}

fn assemble(
    raw_lines: Vec<RawLine>,
    arrivals: Vec<RawArrival>,
    sequences: Vec<(String, RawRouteSequence)>,
    now: DateTime<Utc>,
) -> Result<TflOverview> {
    let routes = line_routes(&sequences);
    let lines = raw_lines
        .into_iter()
        .map(|line| {
            let line_routes = routes.get(&line.id).cloned().unwrap_or_default();
            line_status(line, line_routes)
        })
        .collect::<Vec<_>>();
    let stops = stop_indexes(&sequences);
    let mut by_vehicle: HashMap<(String, String), Vec<RawArrival>> = HashMap::new();
    for arrival in arrivals {
        if !arrival.vehicle_id.trim().is_empty() && arrival.time_to_station >= 0 {
            by_vehicle
                .entry((arrival.line_id.clone(), arrival.vehicle_id.clone()))
                .or_default()
                .push(arrival);
        }
    }
    let line_names = lines
        .iter()
        .map(|line| (line.id.as_str(), line.name.as_str()))
        .collect::<HashMap<_, _>>();
    let mut vehicles = by_vehicle
        .into_iter()
        .filter_map(|((line_id, vehicle_id), arrivals)| {
            vehicle(&line_id, &vehicle_id, arrivals, &stops, &line_names)
        })
        .collect::<Vec<_>>();
    vehicles.sort_by(|a, b| a.line_name.cmp(&b.line_name).then(a.id.cmp(&b.id)));
    let status = if lines.iter().any(|line| line.severity < 10) {
        "degraded"
    } else {
        "connected"
    };
    Ok(TflOverview {
        generated_at: now,
        status: status.into(),
        lines,
        vehicles,
    })
}

fn line_status(line: RawLine, routes: Vec<Vec<TflRoutePoint>>) -> TflLineStatus {
    let status = line
        .line_statuses
        .into_iter()
        .min_by_key(|item| item.status_severity);
    TflLineStatus {
        color: line_color(&line.id).into(),
        id: line.id,
        name: line.name,
        severity: status.as_ref().map_or(0, |item| item.status_severity),
        status: status.as_ref().map_or_else(
            || "Unknown".into(),
            |item| item.status_severity_description.clone(),
        ),
        reason: status
            .and_then(|item| item.reason)
            .filter(|value| !value.trim().is_empty()),
        routes,
    }
}

fn vehicle(
    line_id: &str,
    vehicle_id: &str,
    mut arrivals: Vec<RawArrival>,
    stops: &StopIndexes,
    line_names: &HashMap<&str, &str>,
) -> Option<TflVehicle> {
    arrivals.sort_by_key(|arrival| arrival.time_to_station);
    arrivals.dedup_by(|a, b| a.naptan_id == b.naptan_id && a.time_to_station == b.time_to_station);
    let (by_id, by_name) = stops.get(line_id)?;
    let route = arrivals
        .iter()
        .filter_map(|arrival| {
            let stop = by_id.get(&arrival.naptan_id)?;
            Some(TflStopPrediction {
                station_id: arrival.naptan_id.clone(),
                station_name: arrival.station_name.clone(),
                latitude: stop.lat,
                longitude: stop.lon,
                time_to_station: arrival.time_to_station,
                expected_arrival: arrival.expected_arrival,
                platform_name: arrival.platform_name.clone(),
            })
        })
        .collect::<Vec<_>>();
    let next = arrivals
        .iter()
        .find(|arrival| by_id.contains_key(&arrival.naptan_id))?;
    let next_stop = by_id.get(&next.naptan_id)?;
    let (latitude, longitude, basis) = estimated_start(next, next_stop, by_name);
    Some(TflVehicle {
        id: vehicle_id.into(),
        line_id: line_id.into(),
        line_name: line_names.get(line_id).copied().unwrap_or(line_id).into(),
        color: line_color(line_id).into(),
        station_name: next.station_name.clone(),
        destination_name: next.destination_name.clone(),
        current_location: next.current_location.clone(),
        latitude,
        longitude,
        time_to_station: next.time_to_station,
        expected_arrival: next.expected_arrival,
        position_basis: basis.into(),
        route,
    })
}

fn estimated_start(
    arrival: &RawArrival,
    next: &RawStop,
    by_name: &HashMap<String, RawStop>,
) -> (f64, f64, &'static str) {
    let location = arrival.current_location.trim();
    if let Some((from, to)) = location
        .strip_prefix("Between ")
        .and_then(|value| value.split_once(" and "))
        && let (Some(from), Some(to)) = (station(by_name, from), station(by_name, to))
    {
        let duration = if arrival.time_to_station > 150 {
            arrival.time_to_station + 30
        } else {
            180
        };
        let fraction = (1.0 - arrival.time_to_station as f64 / duration as f64).clamp(0.0, 1.0);
        return (
            from.lat + fraction * (to.lat - from.lat),
            from.lon + fraction * (to.lon - from.lon),
            "between stations",
        );
    }
    for prefix in ["Leaving ", "Left ", "Approaching ", "At "] {
        if let Some(name) = location
            .strip_prefix(prefix)
            .and_then(|value| station(by_name, value))
        {
            return (name.lat, name.lon, "reported location");
        }
    }
    (next.lat, next.lon, "next reported station")
}

fn station<'a>(by_name: &'a HashMap<String, RawStop>, value: &str) -> Option<&'a RawStop> {
    let value = value
        .split_once(", heading")
        .map_or(value, |(name, _)| name)
        .split_once(" towards ")
        .map_or_else(|| value, |(name, _)| name);
    by_name.get(&normalize_station(value))
}

fn normalize_station(value: &str) -> String {
    value
        .trim()
        .trim_end_matches(" Underground Station")
        .trim_end_matches(" Station")
        .to_ascii_lowercase()
        .replace(['’', '\''], "")
        .replace('&', "and")
}

fn valid_coordinates(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude)
}

fn line_color(line: &str) -> &'static str {
    match line {
        "bakerloo" => "#B36305",
        "central" => "#E32017",
        "circle" => "#FFD300",
        "district" => "#00782A",
        "hammersmith-city" => "#F3A9BB",
        "jubilee" => "#A0A5A9",
        "metropolitan" => "#9B0056",
        "northern" => "#000000",
        "piccadilly" => "#003688",
        "victoria" => "#0098D4",
        "waterloo-city" => "#95CDBA",
        "dlr" => "#00A4A7",
        "elizabeth" | "elizabeth-line" => "#6950A1",
        "liberty" | "lioness" | "london-overground" | "mildmay" | "overground" | "suffragette"
        | "weaver" | "windrush" => "#EE7C0E",
        "tram" => "#84B817",
        _ => "#64748B",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_an_estimated_route_and_deduplicates_a_vehicle() {
        let lines = serde_json::from_str(r#"[{"id":"victoria","name":"Victoria","lineStatuses":[{"statusSeverity":10,"statusSeverityDescription":"Good Service"}]}]"#).unwrap();
        let arrivals = serde_json::from_str(r#"[
          {"vehicleId":"201","lineId":"victoria","stationName":"Oxford Circus Underground Station","naptanId":"940GZZLUOXC","destinationName":"Walthamstow Central","timeToStation":60,"currentLocation":"Between Green Park and Oxford Circus","expectedArrival":"2026-08-13T12:01:00Z"},
          {"vehicleId":"201","lineId":"victoria","stationName":"Warren Street Underground Station","naptanId":"940GZZLUWRR","destinationName":"Walthamstow Central","timeToStation":180,"currentLocation":"Between Green Park and Oxford Circus","expectedArrival":"2026-08-13T12:03:00Z"}
        ]"#).unwrap();
        let sequence = serde_json::from_str(r#"{"stopPointSequences":[{"stopPoint":[
          {"id":"green","name":"Green Park Underground Station","lat":51.5067,"lon":-0.1428},
          {"id":"940GZZLUOXC","name":"Oxford Circus Underground Station","lat":51.5152,"lon":-0.1419},
          {"id":"940GZZLUWRR","name":"Warren Street Underground Station","lat":51.5247,"lon":-0.1384}
        ]}]}"#).unwrap();
        let overview = assemble(
            lines,
            arrivals,
            vec![("victoria".into(), sequence)],
            Utc::now(),
        )
        .unwrap();
        assert_eq!(overview.vehicles.len(), 1);
        assert_eq!(overview.lines[0].routes.len(), 1);
        assert_eq!(overview.lines[0].routes[0].len(), 3);
        assert_eq!(overview.lines[0].routes[0][1].station_id, "940GZZLUOXC");
        assert_eq!(overview.vehicles[0].route.len(), 2);
        assert_eq!(overview.vehicles[0].route[0].station_id, "940GZZLUOXC");
        assert!(overview.vehicles[0].route[0].expected_arrival.is_some());
        assert_eq!(overview.vehicles[0].position_basis, "between stations");
        assert!(overview.vehicles[0].latitude > 51.5067);
    }
}

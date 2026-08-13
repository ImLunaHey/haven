use std::collections::HashMap;

use anyhow::{Context, Result};
use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use gtfs_realtime::{FeedMessage, TripUpdate, trip_descriptor, trip_update};
use gtfs_structures::{Gtfs, Trip};

use crate::{RailOverview, RailStopPrediction, RailVehicle};

use super::Provider;

#[derive(Debug, Clone)]
pub struct StaticNetwork {
    provider: Provider,
    timezone: Tz,
    trips: HashMap<String, StaticTrip>,
}

#[derive(Debug, Clone)]
struct StaticTrip {
    route_id: String,
    route_name: String,
    color: String,
    destination_name: String,
    vehicle_name: String,
    stops: Vec<StaticStop>,
}

#[derive(Debug, Clone)]
struct StaticStop {
    id: String,
    name: String,
    latitude: f64,
    longitude: f64,
    arrival_seconds: Option<u32>,
    departure_seconds: Option<u32>,
    sequence: u32,
    platform_name: String,
}

pub fn parse_static(gtfs: Gtfs, provider: Provider) -> Result<StaticNetwork> {
    let timezone = gtfs
        .agencies
        .first()
        .context("GTFS schedule has no agency")?
        .timezone
        .parse::<Tz>()
        .context("GTFS agency timezone is invalid")?;
    let trips = gtfs
        .trips
        .values()
        .filter_map(|trip| static_trip(&gtfs, trip, provider))
        .map(|trip| (trip.0, trip.1))
        .collect();
    Ok(StaticNetwork {
        provider,
        timezone,
        trips,
    })
}

fn static_trip(gtfs: &Gtfs, trip: &Trip, provider: Provider) -> Option<(String, StaticTrip)> {
    let route = gtfs.routes.get(&trip.route_id)?;
    let stops = trip
        .stop_times
        .iter()
        .filter_map(|stop_time| {
            let latitude = stop_time.stop.latitude?;
            let longitude = stop_time.stop.longitude?;
            valid_coordinates(latitude, longitude).then(|| StaticStop {
                id: stop_time.stop.id.clone(),
                name: stop_time
                    .stop
                    .name
                    .clone()
                    .unwrap_or_else(|| stop_time.stop.id.clone()),
                latitude,
                longitude,
                arrival_seconds: stop_time.arrival_time,
                departure_seconds: stop_time.departure_time,
                sequence: stop_time.stop_sequence,
                platform_name: stop_time.stop.platform_code.clone().unwrap_or_default(),
            })
        })
        .collect::<Vec<_>>();
    if stops.len() < 2 {
        return None;
    }
    let route_name = route
        .short_name
        .clone()
        .or_else(|| route.long_name.clone())
        .unwrap_or_else(|| provider.name.into());
    let destination_name = trip
        .trip_headsign
        .clone()
        .filter(|headsign| headsign.chars().any(char::is_alphabetic))
        .or_else(|| stops.last().map(|stop| stop.name.clone()))
        .unwrap_or_default();
    let color = route.color.map_or_else(
        || provider.fallback_color.into(),
        |color| format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b),
    );
    Some((
        trip.id.clone(),
        StaticTrip {
            route_id: trip.route_id.clone(),
            route_name,
            color,
            destination_name,
            vehicle_name: trip
                .trip_short_name
                .clone()
                .or_else(|| trip.trip_headsign.clone())
                .unwrap_or_else(|| trip.id.clone()),
            stops,
        },
    ))
}

pub fn assemble(network: &StaticNetwork, feed: FeedMessage, now: DateTime<Utc>) -> RailOverview {
    let generated_at = feed_time(&feed, now);
    let mut vehicles = feed
        .entity
        .into_iter()
        .filter_map(|entity| {
            let update = entity.trip_update?;
            vehicle(network, &entity.id, update, now)
        })
        .collect::<Vec<_>>();
    vehicles.sort_by(|a, b| {
        a.expected_arrival
            .cmp(&b.expected_arrival)
            .then(a.id.cmp(&b.id))
    });
    vehicles.truncate(1_000);
    RailOverview {
        provider_id: network.provider.id.into(),
        provider_name: network.provider.name.into(),
        attribution_url: network.provider.attribution_url.into(),
        generated_at,
        status: "connected".into(),
        vehicles,
    }
}

fn feed_time(feed: &FeedMessage, fallback: DateTime<Utc>) -> DateTime<Utc> {
    feed.header
        .timestamp
        .and_then(|value| i64::try_from(value).ok())
        .and_then(|value| DateTime::from_timestamp(value, 0))
        .unwrap_or(fallback)
}

fn vehicle(
    network: &StaticNetwork,
    entity_id: &str,
    update: TripUpdate,
    now: DateTime<Utc>,
) -> Option<RailVehicle> {
    if update.trip.schedule_relationship
        == Some(trip_descriptor::ScheduleRelationship::Canceled as i32)
    {
        return None;
    }
    let trip_id = update.trip.trip_id.as_deref()?;
    let trip = network.trips.get(trip_id)?;
    let date = update
        .trip
        .start_date
        .as_deref()
        .and_then(parse_service_date)
        .unwrap_or_else(|| now.with_timezone(&network.timezone).date_naive());
    let predictions = predictions(network.timezone, trip, &update, date, now);
    let next_index = predictions.iter().position(|stop| {
        stop.expected_arrival
            .is_some_and(|expected| expected >= now - Duration::minutes(2))
    })?;
    let last_expected = predictions.last()?.expected_arrival?;
    if last_expected < now - Duration::minutes(2)
        || predictions[next_index].expected_arrival? > now + Duration::hours(12)
    {
        return None;
    }
    let next = &predictions[next_index];
    let previous = next_index
        .checked_sub(1)
        .and_then(|index| predictions.get(index));
    let (latitude, longitude, position_basis) = estimate_position(previous, next, now);
    let vehicle_id = update
        .vehicle
        .and_then(|vehicle| vehicle.label.or(vehicle.id))
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            if trip.vehicle_name.trim().is_empty() {
                entity_id.into()
            } else {
                trip.vehicle_name.clone()
            }
        });
    Some(RailVehicle {
        id: vehicle_id,
        route_id: trip.route_id.clone(),
        route_name: trip.route_name.clone(),
        color: trip.color.clone(),
        station_name: next.station_name.clone(),
        destination_name: trip.destination_name.clone(),
        latitude,
        longitude,
        time_to_station: next.time_to_station,
        expected_arrival: next.expected_arrival,
        position_basis: position_basis.into(),
        route: predictions,
    })
}

fn predictions(
    timezone: Tz,
    trip: &StaticTrip,
    update: &TripUpdate,
    date: NaiveDate,
    now: DateTime<Utc>,
) -> Vec<RailStopPrediction> {
    let updates_by_sequence = stop_updates(trip, update);
    let mut delay = update.delay.unwrap_or_default();
    trip.stops
        .iter()
        .filter_map(|stop| {
            let realtime = updates_by_sequence.get(&stop.sequence).copied();
            let event = realtime.and_then(|item| item.arrival.as_ref().or(item.departure.as_ref()));
            if let Some(next_delay) = event.and_then(|item| item.delay) {
                delay = next_delay;
            }
            let scheduled_seconds = stop.arrival_seconds.or(stop.departure_seconds)?;
            let expected = event
                .and_then(|item| item.time)
                .and_then(|timestamp| DateTime::from_timestamp(timestamp, 0))
                .or_else(|| scheduled_time(timezone, date, scheduled_seconds, delay))?;
            let platform_name = realtime
                .and_then(|item| item.stop_time_properties.as_ref())
                .and_then(|properties| properties.assigned_stop_id.as_deref())
                .and_then(|assigned| platform_from_stop_id(assigned))
                .unwrap_or_else(|| stop.platform_name.clone());
            Some(RailStopPrediction {
                station_id: stop.id.clone(),
                station_name: stop.name.clone(),
                latitude: stop.latitude,
                longitude: stop.longitude,
                time_to_station: (expected - now).num_seconds(),
                expected_arrival: Some(expected),
                platform_name,
            })
        })
        .collect()
}

fn stop_updates<'a>(
    trip: &StaticTrip,
    update: &'a TripUpdate,
) -> HashMap<u32, &'a trip_update::StopTimeUpdate> {
    let mut updates = HashMap::new();
    for stop in &update.stop_time_update {
        if let Some(sequence) = stop.stop_sequence {
            updates.insert(sequence, stop);
        } else if let Some(stop_id) = stop.stop_id.as_deref()
            && let Some(static_stop) = trip.stops.iter().find(|item| item.id == stop_id)
        {
            updates.insert(static_stop.sequence, stop);
        }
    }
    updates
}

fn scheduled_time(
    timezone: Tz,
    date: NaiveDate,
    seconds: u32,
    delay: i32,
) -> Option<DateTime<Utc>> {
    let midnight = date.and_hms_opt(0, 0, 0)?;
    let local = midnight + Duration::seconds(i64::from(seconds) + i64::from(delay));
    timezone
        .from_local_datetime(&local)
        .earliest()
        .map(|value| value.to_utc())
}

fn estimate_position(
    previous: Option<&RailStopPrediction>,
    next: &RailStopPrediction,
    now: DateTime<Utc>,
) -> (f64, f64, &'static str) {
    let Some(previous) = previous else {
        return (next.latitude, next.longitude, "next predicted station");
    };
    let (Some(start), Some(end)) = (previous.expected_arrival, next.expected_arrival) else {
        return (next.latitude, next.longitude, "next predicted station");
    };
    let duration = (end - start).num_milliseconds();
    if duration <= 0 {
        return (next.latitude, next.longitude, "next predicted station");
    }
    let fraction = ((now - start).num_milliseconds() as f64 / duration as f64).clamp(0.0, 1.0);
    (
        previous.latitude + fraction * (next.latitude - previous.latitude),
        previous.longitude + fraction * (next.longitude - previous.longitude),
        "GTFS-Realtime timetable",
    )
}

fn parse_service_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y%m%d").ok()
}

fn platform_from_stop_id(value: &str) -> Option<String> {
    value
        .rsplit_once('_')
        .map(|(_, platform)| platform)
        .filter(|platform| !platform.is_empty())
        .map(|platform| format!("Platform {platform}"))
}

fn valid_coordinates(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_time_uses_the_agency_timezone() {
        let date = NaiveDate::from_ymd_opt(2026, 8, 13).unwrap();
        let time = scheduled_time(chrono_tz::Europe::Brussels, date, 7 * 3_600, 600).unwrap();
        assert_eq!(time.to_rfc3339(), "2026-08-13T05:10:00+00:00");
    }

    #[test]
    fn extracts_an_assigned_platform() {
        assert_eq!(
            platform_from_stop_id("st_pancras_international_8"),
            Some("Platform 8".into())
        );
    }
}

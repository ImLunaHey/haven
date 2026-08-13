use std::collections::{HashMap, HashSet};

use crate::TflRoutePoint;

use super::{RawRouteSequence, RawStop, normalize_station, valid_coordinates};

pub(super) type StopIndexes = HashMap<String, (HashMap<String, RawStop>, HashMap<String, RawStop>)>;

pub(super) fn stop_indexes(sequences: &[(String, RawRouteSequence)]) -> StopIndexes {
    sequences
        .iter()
        .map(|(line, sequence)| {
            let mut by_id = HashMap::new();
            let mut by_name = HashMap::new();
            for stop in sequence
                .stop_point_sequences
                .iter()
                .flat_map(|item| &item.stop_point)
            {
                if valid_coordinates(stop.lat, stop.lon) {
                    by_name
                        .entry(normalize_station(&stop.name))
                        .or_insert_with(|| stop.clone());
                    by_id.entry(stop.id.clone()).or_insert_with(|| stop.clone());
                }
            }
            (line.clone(), (by_id, by_name))
        })
        .collect()
}

pub(super) fn line_routes(
    sequences: &[(String, RawRouteSequence)],
) -> HashMap<String, Vec<Vec<TflRoutePoint>>> {
    sequences
        .iter()
        .map(|(line, sequence)| {
            let mut seen = HashSet::new();
            let routes = sequence
                .stop_point_sequences
                .iter()
                .filter_map(|item| {
                    let stops = item
                        .stop_point
                        .iter()
                        .filter(|stop| valid_coordinates(stop.lat, stop.lon))
                        .collect::<Vec<_>>();
                    if stops.len() < 2 {
                        return None;
                    }
                    let forward = stops
                        .iter()
                        .map(|stop| stop.id.as_str())
                        .collect::<Vec<_>>()
                        .join("|");
                    let reverse = stops
                        .iter()
                        .rev()
                        .map(|stop| stop.id.as_str())
                        .collect::<Vec<_>>()
                        .join("|");
                    if !seen.insert(forward.min(reverse)) {
                        return None;
                    }
                    Some(
                        stops
                            .into_iter()
                            .map(|stop| TflRoutePoint {
                                station_id: stop.id.clone(),
                                station_name: stop.name.clone(),
                                latitude: stop.lat,
                                longitude: stop.lon,
                            })
                            .collect(),
                    )
                })
                .collect();
            (line.clone(), routes)
        })
        .collect()
}

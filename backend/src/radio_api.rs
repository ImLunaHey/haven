use crate::{
    AppState, RadioFacets, RadioPlayback, RadioStation,
    integrations::radio_browser::{self, RadioBrowse},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub(crate) struct RadioStationQuery {
    query: Option<String>,
    tag: Option<String>,
    language: Option<String>,
    country: Option<String>,
    #[serde(default)]
    local: bool,
    limit: Option<usize>,
}

pub(crate) async fn radio_stations(
    State(state): State<AppState>,
    Query(query): Query<RadioStationQuery>,
) -> Result<Json<Vec<RadioStation>>, StatusCode> {
    let limit = query.limit.unwrap_or(60);
    let browse = radio_browse(&state, query)?;
    radio_browser::stations(browse, limit)
        .await
        .map(Json)
        .map_err(|error| {
            tracing::warn!(%error, "Radio Browser station query failed");
            StatusCode::BAD_GATEWAY
        })
}

pub(crate) async fn radio_facets() -> Result<Json<RadioFacets>, StatusCode> {
    radio_browser::facets().await.map(Json).map_err(|error| {
        tracing::warn!(%error, "Radio Browser facets query failed");
        StatusCode::BAD_GATEWAY
    })
}

pub(crate) async fn radio_playback(
    Path(id): Path<String>,
) -> Result<Json<RadioPlayback>, StatusCode> {
    uuid::Uuid::parse_str(&id).map_err(|_| StatusCode::BAD_REQUEST)?;
    radio_browser::playback(&id)
        .await
        .map(Json)
        .map_err(|error| {
            tracing::warn!(%error, "Radio Browser station resolution failed");
            StatusCode::BAD_GATEWAY
        })
}

fn radio_browse(state: &AppState, query: RadioStationQuery) -> Result<RadioBrowse, StatusCode> {
    let selected = selected_filter_count(&query);
    if selected > 1 || query.limit.is_some_and(|limit| !(1..=100).contains(&limit)) {
        return Err(StatusCode::BAD_REQUEST);
    }
    if let Some(value) = query.query {
        return Ok(RadioBrowse::Search(value));
    }
    if let Some(value) = query.tag {
        return Ok(RadioBrowse::Tag(value));
    }
    if let Some(value) = query.language {
        return Ok(RadioBrowse::Language(value));
    }
    if let Some(value) = query.country {
        return Ok(RadioBrowse::Country(value));
    }
    if query.local {
        let config = state.config.load();
        return match (config.household.latitude, config.household.longitude) {
            (Some(latitude), Some(longitude)) => Ok(RadioBrowse::Local {
                latitude,
                longitude,
            }),
            _ => Err(StatusCode::UNPROCESSABLE_ENTITY),
        };
    }
    Ok(RadioBrowse::Popular)
}

fn selected_filter_count(query: &RadioStationQuery) -> usize {
    [
        query.query.is_some(),
        query.tag.is_some(),
        query.language.is_some(),
        query.country.is_some(),
        query.local,
    ]
    .into_iter()
    .filter(|selected| *selected)
    .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_ambiguous_station_filters() {
        let query = RadioStationQuery {
            query: Some("jazz".into()),
            tag: Some("news".into()),
            ..RadioStationQuery::default()
        };
        assert_eq!(selected_filter_count(&query), 2);
    }
}

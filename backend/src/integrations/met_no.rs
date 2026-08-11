use crate::domain::{WeatherForecast, WeatherForecastPoint};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::collections::HashMap;

const ENDPOINT: &str = "https://api.met.no/weatherapi/locationforecast/2.0/compact";

#[derive(Debug, Deserialize)]
struct MetResponse {
    properties: Properties,
}

#[derive(Debug, Deserialize)]
struct Properties {
    timeseries: Vec<TimeSeries>,
}

#[derive(Debug, Deserialize)]
struct TimeSeries {
    time: DateTime<Utc>,
    data: ForecastData,
}

#[derive(Debug, Deserialize)]
struct ForecastData {
    instant: InstantData,
    next_1_hours: Option<PeriodData>,
    next_6_hours: Option<PeriodData>,
}

#[derive(Debug, Deserialize)]
struct InstantData {
    details: InstantDetails,
}

#[derive(Debug, Deserialize)]
struct InstantDetails {
    air_temperature: f64,
    wind_speed: f64,
    wind_from_direction: f64,
    relative_humidity: Option<f64>,
    air_pressure_at_sea_level: Option<f64>,
    cloud_area_fraction: Option<f64>,
    dew_point_temperature: Option<f64>,
    ultraviolet_index_clear_sky: Option<f64>,
    visibility: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct PeriodData {
    summary: PeriodSummary,
    details: PeriodDetails,
}

#[derive(Debug, Deserialize)]
struct PeriodSummary {
    symbol_code: String,
}

#[derive(Debug, Default, Deserialize)]
struct PeriodDetails {
    precipitation_amount: Option<f64>,
    probability_of_precipitation: Option<f64>,
}

pub async fn fetch(
    client: &reqwest::Client,
    latitude: f64,
    longitude: f64,
    user_agent: &str,
) -> Result<WeatherForecast> {
    let response = client
        .get(ENDPOINT)
        .header(reqwest::header::USER_AGENT, user_agent)
        .query(&[("lat", latitude), ("lon", longitude)])
        .send()
        .await
        .context("Met.no request failed")?
        .error_for_status()
        .context("Met.no returned an error response")?
        .json::<MetResponse>()
        .await
        .context("Met.no response was invalid")?;
    parse(response)
}

fn parse(response: MetResponse) -> Result<WeatherForecast> {
    ensure!(
        !response.properties.timeseries.is_empty(),
        "Met.no returned no forecast points"
    );
    let mut daily_lows = HashMap::new();
    for point in &response.properties.timeseries {
        let temperature = point.data.instant.details.air_temperature;
        ensure!(
            temperature.is_finite(),
            "Met.no returned an invalid temperature"
        );
        daily_lows
            .entry(point.time.date_naive())
            .and_modify(|low: &mut f64| *low = low.min(temperature))
            .or_insert(temperature);
    }
    let points = response
        .properties
        .timeseries
        .into_iter()
        .map(|point| {
            let details = point.data.instant.details;
            let period = point.data.next_1_hours.or(point.data.next_6_hours);
            let forecast_condition = period
                .as_ref()
                .map(|value| value.summary.symbol_code.as_str())
                .map(condition)
                .unwrap_or("exceptional");
            let period_details = period.map(|value| value.details).unwrap_or_default();
            WeatherForecastPoint {
                timestamp: point.time,
                condition: forecast_condition.into(),
                temperature: details.air_temperature,
                temperature_low: daily_lows[&point.time.date_naive()],
                precipitation_probability: period_details
                    .probability_of_precipitation
                    .unwrap_or_else(|| {
                        period_details
                            .precipitation_amount
                            .filter(|amount| *amount > 0.0)
                            .map_or(0.0, |_| 100.0)
                    })
                    .clamp(0.0, 100.0),
                wind_speed: (details.wind_speed * 3.6).max(0.0),
                wind_bearing: details.wind_from_direction.rem_euclid(360.0),
                humidity: finite(details.relative_humidity),
                pressure: finite(details.air_pressure_at_sea_level),
                cloud_coverage: finite(details.cloud_area_fraction),
                precipitation: finite(period_details.precipitation_amount),
                dew_point: finite(details.dew_point_temperature),
                uv_index: finite(details.ultraviolet_index_clear_sky),
                visibility: finite(details.visibility),
            }
        })
        .collect();
    Ok(WeatherForecast {
        generated_at: Utc::now(),
        unit: "°C".into(),
        points,
    })
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

fn condition(symbol: &str) -> &'static str {
    let symbol = symbol
        .strip_suffix("_day")
        .or_else(|| symbol.strip_suffix("_night"))
        .or_else(|| symbol.strip_suffix("_polartwilight"))
        .unwrap_or(symbol);
    if symbol == "clearsky" {
        "sunny"
    } else if matches!(symbol, "fair" | "partlycloudy") {
        "partly_cloudy"
    } else if symbol == "cloudy" {
        "cloudy"
    } else if symbol == "fog" {
        "fog"
    } else if symbol.contains("thunder") {
        "lightning_rainy"
    } else if symbol.contains("snow") || symbol.contains("sleet") {
        "snowy"
    } else if symbol.contains("rain") {
        "rainy"
    } else {
        "exceptional"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_met_symbols_and_rich_current_details() {
        let response: MetResponse = serde_json::from_str(
            r#"{"properties":{"timeseries":[{"time":"2026-08-11T02:00:00Z","data":{"instant":{"details":{"air_temperature":17.5,"wind_speed":2.5,"wind_from_direction":102.0,"relative_humidity":74.3,"air_pressure_at_sea_level":1023.8,"cloud_area_fraction":43.0}},"next_1_hours":{"summary":{"symbol_code":"partlycloudy_night"},"details":{"precipitation_amount":0.0}}}}]}}"#,
        )
        .expect("fixture");
        let forecast = parse(response).expect("forecast");
        let point = &forecast.points[0];
        assert_eq!(point.condition, "partly_cloudy");
        assert_eq!(point.humidity, Some(74.3));
        assert_eq!(point.pressure, Some(1023.8));
        assert_eq!(point.wind_speed, 9.0);
    }

    #[test]
    fn maps_precipitation_and_thunder_variants() {
        assert_eq!(condition("heavyrainandthunder_day"), "lightning_rainy");
        assert_eq!(condition("lightsnow_night"), "snowy");
        assert_eq!(condition("lightrain"), "rainy");
        assert_eq!(condition("unknown"), "exceptional");
    }
}

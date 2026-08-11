use crate::domain::{WeatherForecast, WeatherForecastPoint};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::collections::HashMap;

const ENDPOINT: &str = "https://api.open-meteo.com/v1/forecast";

#[derive(Debug, Deserialize)]
struct OpenMeteoResponse {
    hourly: HourlyForecast,
}

#[derive(Debug, Deserialize)]
struct HourlyForecast {
    time: Vec<i64>,
    temperature_2m: Vec<f64>,
    precipitation_probability: Vec<f64>,
    weather_code: Vec<u16>,
    wind_speed_10m: Vec<f64>,
    wind_direction_10m: Vec<f64>,
    relative_humidity_2m: Vec<f64>,
    surface_pressure: Vec<f64>,
    cloud_cover: Vec<f64>,
    precipitation: Vec<f64>,
    dew_point_2m: Vec<f64>,
    uv_index: Vec<f64>,
    visibility: Vec<f64>,
}

pub async fn fetch(
    client: &reqwest::Client,
    latitude: f64,
    longitude: f64,
) -> Result<WeatherForecast> {
    let response = client
        .get(ENDPOINT)
        .query(&[
            ("latitude", latitude.to_string()),
            ("longitude", longitude.to_string()),
            (
                "hourly",
                "temperature_2m,relative_humidity_2m,surface_pressure,cloud_cover,precipitation,precipitation_probability,weather_code,wind_speed_10m,wind_direction_10m,dew_point_2m,uv_index,visibility".into(),
            ),
            ("forecast_hours", "168".into()),
            ("timezone", "UTC".into()),
            ("timeformat", "unixtime".into()),
        ])
        .send()
        .await
        .context("Open-Meteo request failed")?
        .error_for_status()
        .context("Open-Meteo returned an error response")?
        .json::<OpenMeteoResponse>()
        .await
        .context("Open-Meteo response was invalid")?;
    parse(response)
}

fn parse(response: OpenMeteoResponse) -> Result<WeatherForecast> {
    let hourly = response.hourly;
    let count = hourly.time.len();
    ensure!(
        count > 0
            && hourly.temperature_2m.len() == count
            && hourly.precipitation_probability.len() == count
            && hourly.weather_code.len() == count
            && hourly.wind_speed_10m.len() == count
            && hourly.wind_direction_10m.len() == count
            && hourly.relative_humidity_2m.len() == count
            && hourly.surface_pressure.len() == count
            && hourly.cloud_cover.len() == count
            && hourly.precipitation.len() == count
            && hourly.dew_point_2m.len() == count
            && hourly.uv_index.len() == count
            && hourly.visibility.len() == count,
        "Open-Meteo hourly arrays have inconsistent lengths"
    );

    let timestamps = hourly
        .time
        .iter()
        .map(|timestamp| DateTime::<Utc>::from_timestamp(*timestamp, 0))
        .collect::<Option<Vec<_>>>()
        .context("Open-Meteo returned an invalid timestamp")?;
    let mut daily_lows = HashMap::new();
    for (timestamp, temperature) in timestamps.iter().zip(&hourly.temperature_2m) {
        daily_lows
            .entry(timestamp.date_naive())
            .and_modify(|low: &mut f64| *low = low.min(*temperature))
            .or_insert(*temperature);
    }
    let points = timestamps
        .into_iter()
        .enumerate()
        .map(|(index, timestamp)| WeatherForecastPoint {
            timestamp,
            condition: condition(hourly.weather_code[index]).into(),
            temperature: hourly.temperature_2m[index],
            temperature_low: daily_lows[&timestamp.date_naive()],
            precipitation_probability: hourly.precipitation_probability[index].clamp(0.0, 100.0),
            wind_speed: hourly.wind_speed_10m[index].max(0.0),
            wind_bearing: hourly.wind_direction_10m[index].rem_euclid(360.0),
            humidity: finite(hourly.relative_humidity_2m[index]),
            pressure: finite(hourly.surface_pressure[index]),
            cloud_coverage: finite(hourly.cloud_cover[index]),
            precipitation: finite(hourly.precipitation[index]),
            dew_point: finite(hourly.dew_point_2m[index]),
            uv_index: finite(hourly.uv_index[index]),
            visibility: finite(hourly.visibility[index]),
        })
        .collect();
    Ok(WeatherForecast {
        generated_at: Utc::now(),
        unit: "°C".into(),
        points,
    })
}

fn finite(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

fn condition(code: u16) -> &'static str {
    match code {
        0 => "sunny",
        1 | 2 => "partly_cloudy",
        3 => "cloudy",
        45 | 48 => "fog",
        51 | 53 | 55 | 56 | 57 => "rainy",
        61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => "rainy",
        71 | 73 | 75 | 77 | 85 | 86 => "snowy",
        95 | 96 | 99 => "lightning_rainy",
        _ => "exceptional",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_wmo_conditions() {
        assert_eq!(condition(0), "sunny");
        assert_eq!(condition(45), "fog");
        assert_eq!(condition(82), "rainy");
        assert_eq!(condition(95), "lightning_rainy");
        assert_eq!(condition(999), "exceptional");
    }

    #[test]
    fn rejects_misaligned_forecast_arrays() {
        let result = parse(OpenMeteoResponse {
            hourly: HourlyForecast {
                time: vec![1_700_000_000],
                temperature_2m: vec![],
                precipitation_probability: vec![10.0],
                weather_code: vec![0],
                wind_speed_10m: vec![3.0],
                wind_direction_10m: vec![180.0],
                relative_humidity_2m: vec![70.0],
                surface_pressure: vec![1_015.0],
                cloud_cover: vec![10.0],
                precipitation: vec![0.0],
                dew_point_2m: vec![8.0],
                uv_index: vec![1.0],
                visibility: vec![10_000.0],
            },
        });
        assert!(result.is_err());
    }
}

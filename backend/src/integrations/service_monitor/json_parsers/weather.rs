use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::{
    capabilities::{boolean, first_object_number, number},
    json_fallbacks::parse_weather_values,
};

type Field = (&'static str, CapabilityKind, Option<&'static str>);

const MET_NO: &[Field] = &[
    (
        "/properties/timeseries/0/data/instant/details/air_temperature",
        CapabilityKind::Temperature,
        Some("°C"),
    ),
    (
        "/properties/timeseries/0/data/instant/details/relative_humidity",
        CapabilityKind::Humidity,
        Some("%"),
    ),
    (
        "/properties/timeseries/0/data/instant/details/air_pressure_at_sea_level",
        CapabilityKind::AtmosphericPressure,
        Some("hPa"),
    ),
    (
        "/properties/timeseries/0/data/instant/details/wind_speed",
        CapabilityKind::WindSpeed,
        Some("m/s"),
    ),
];
const OPEN_WEATHER: &[Field] = &[
    ("/main/temp", CapabilityKind::Temperature, Some("K")),
    ("/main/humidity", CapabilityKind::Humidity, Some("%")),
    (
        "/main/pressure",
        CapabilityKind::AtmosphericPressure,
        Some("hPa"),
    ),
    ("/wind/speed", CapabilityKind::WindSpeed, Some("m/s")),
];
const ACCUWEATHER: &[Field] = &[
    (
        "/0/Temperature/Metric/Value",
        CapabilityKind::Temperature,
        Some("°C"),
    ),
    ("/0/RelativeHumidity", CapabilityKind::Humidity, Some("%")),
    (
        "/0/Pressure/Metric/Value",
        CapabilityKind::AtmosphericPressure,
        Some("hPa"),
    ),
    (
        "/0/Wind/Speed/Metric/Value",
        CapabilityKind::WindSpeed,
        Some("km/h"),
    ),
];
const TOMORROW: &[Field] = &[
    (
        "/data/values/temperature",
        CapabilityKind::Temperature,
        Some("°C"),
    ),
    ("/data/values/humidity", CapabilityKind::Humidity, Some("%")),
    (
        "/data/values/pressureSeaLevel",
        CapabilityKind::AtmosphericPressure,
        Some("hPa"),
    ),
    (
        "/data/values/windSpeed",
        CapabilityKind::WindSpeed,
        Some("m/s"),
    ),
];
const WEATHERFLOW: &[Field] = &[
    (
        "/obs/0/air_temperature",
        CapabilityKind::Temperature,
        Some("°C"),
    ),
    (
        "/obs/0/relative_humidity",
        CapabilityKind::Humidity,
        Some("%"),
    ),
    (
        "/obs/0/station_pressure",
        CapabilityKind::AtmosphericPressure,
        Some("hPa"),
    ),
    ("/obs/0/wind_avg", CapabilityKind::WindSpeed, Some("m/s")),
];
const NWS: &[Field] = &[
    (
        "/properties/temperature/value",
        CapabilityKind::Temperature,
        Some("°C"),
    ),
    (
        "/properties/relativeHumidity/value",
        CapabilityKind::Humidity,
        Some("%"),
    ),
    (
        "/properties/barometricPressure/value",
        CapabilityKind::AtmosphericPressure,
        Some("Pa"),
    ),
    (
        "/properties/windSpeed/value",
        CapabilityKind::WindSpeed,
        Some("km/h"),
    ),
];
const BUIENRADAR: &[Field] = &[
    (
        "/actual/stationmeasurements/0/temperature",
        CapabilityKind::Temperature,
        Some("°C"),
    ),
    (
        "/actual/stationmeasurements/0/humidity",
        CapabilityKind::Humidity,
        Some("%"),
    ),
    (
        "/actual/stationmeasurements/0/airpressure",
        CapabilityKind::AtmosphericPressure,
        Some("hPa"),
    ),
    (
        "/actual/stationmeasurements/0/windspeed",
        CapabilityKind::WindSpeed,
        Some("m/s"),
    ),
];
const GENERIC: &[Field] = &[
    ("/temperature", CapabilityKind::Temperature, Some("°C")),
    ("/humidity", CapabilityKind::Humidity, Some("%")),
    (
        "/pressure",
        CapabilityKind::AtmosphericPressure,
        Some("hPa"),
    ),
    ("/wind_speed", CapabilityKind::WindSpeed, Some("m/s")),
];
const WAQI: &[Field] = &[
    ("/data/aqi", CapabilityKind::Aqi, None),
    ("/data/iaqi/pm25/v", CapabilityKind::Pm25, Some("µg/m³")),
    ("/data/iaqi/pm10/v", CapabilityKind::Pm10, Some("µg/m³")),
];
const AIRNOW: &[Field] = &[("/0/AQI", CapabilityKind::Aqi, None)];
const OPENUV: &[Field] = &[("/result/uv", CapabilityKind::UvIndex, None)];

pub(in crate::integrations::service_monitor) fn parse_weather(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    if kind == ServiceKind::ForecastSolar {
        if let Some(watts) = first_object_number(value.pointer("/result/watts")) {
            output.push(number(CapabilityKind::Power, watts, Some("W")));
        }
        if let Some(watt_hours) = first_object_number(value.pointer("/result/watt_hours_day")) {
            output.push(number(CapabilityKind::Energy, watt_hours, Some("Wh")));
        }
        return Some(output);
    }
    parse_weather_values(&mut output, value, fields(kind)?);
    Some(output)
}

fn fields(kind: ServiceKind) -> Option<&'static [Field]> {
    match kind {
        ServiceKind::MetNo => Some(MET_NO),
        ServiceKind::Openweathermap => Some(OPEN_WEATHER),
        ServiceKind::Accuweather => Some(ACCUWEATHER),
        ServiceKind::Tomorrowio => Some(TOMORROW),
        ServiceKind::Weatherflow => Some(WEATHERFLOW),
        ServiceKind::Nws => Some(NWS),
        ServiceKind::Buienradar => Some(BUIENRADAR),
        ServiceKind::MeteoFrance | ServiceKind::Aemet | ServiceKind::Smhi | ServiceKind::Ipma => {
            Some(GENERIC)
        }
        ServiceKind::Waqi => Some(WAQI),
        ServiceKind::Airnow => Some(AIRNOW),
        ServiceKind::Openuv => Some(OPENUV),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_met_no_climate_fields() {
        let value = serde_json::json!({"properties":{"timeseries":[{"data":{"instant":{"details":{"air_temperature":12.5,"relative_humidity":70.0,"air_pressure_at_sea_level":1012.0,"wind_speed":2.3}}}}]}});
        assert_eq!(parse_weather(ServiceKind::MetNo, &value).unwrap().len(), 5);
    }

    #[test]
    fn parses_air_quality_and_solar_payloads() {
        let waqi = serde_json::json!({"data":{"aqi":42,"iaqi":{"pm25":{"v":4},"pm10":{"v":7}}}});
        assert_eq!(parse_weather(ServiceKind::Waqi, &waqi).unwrap().len(), 4);
        let solar = serde_json::json!({"result":{"watts":{"12:00":1200},"watt_hours_day":{"2026-08-10":5400}}});
        assert_eq!(
            parse_weather(ServiceKind::ForecastSolar, &solar)
                .unwrap()
                .len(),
            3
        );
    }
}

use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_weather_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let url = endpoint(target, path(target.kind))?;
    let request = client.get(url.clone());
    let request = match target.kind {
        MetNo | Nws => request.header("User-Agent", "Haven/0.1 home-automation"),
        Openweathermap => query(client, url, "appid", required_token(target)?),
        Accuweather | Tomorrowio => query(client, url, "apikey", required_token(target)?),
        Weatherflow | Waqi => query(client, url, "token", required_token(target)?),
        MeteoFrance => request.bearer_auth(required_token(target)?),
        Aemet => query(client, url, "api_key", required_token(target)?),
        Airnow => query(client, url, "API_KEY", required_token(target)?),
        Openuv => request.header("x-access-token", required_token(target)?),
        Buienradar | Smhi | Ipma | ForecastSolar => request,
        _ => return Ok(None),
    };
    Ok(Some((request, ResponseFormat::Json)))
}

fn query(client: &Client, mut url: reqwest::Url, name: &str, value: &str) -> RequestBuilder {
    url.query_pairs_mut().append_pair(name, value);
    client.get(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            kind,
            base_url: "https://weather.example.test".into(),
            token: "token".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_public_query_and_header_authentication() {
        let client = Client::new();
        let met = build_weather_request(&client, &target(ServiceKind::MetNo))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(met.headers().contains_key("user-agent"));
        let open_weather = build_weather_request(&client, &target(ServiceKind::Openweathermap))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(open_weather.url().query().unwrap().contains("appid=token"));
        let uv = build_weather_request(&client, &target(ServiceKind::Openuv))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert_eq!(uv.headers()["x-access-token"], "token");
    }
}

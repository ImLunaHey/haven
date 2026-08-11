use super::mapping::{self, ApiFacet, ApiStation};
use crate::{RadioFacets, RadioPlayback, RadioStation};
use anyhow::{Context, Result};
use reqwest::{Client, Url};
use serde::{Deserialize, de::DeserializeOwned};
use std::time::Duration;
use uuid::Uuid;

const DIRECTORY: &str = "https://all.api.radio-browser.info/json/servers";
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum RadioBrowse {
    Popular,
    Search(String),
    Tag(String),
    Language(String),
    Country(String),
    Local { latitude: f64, longitude: f64 },
}

#[derive(Debug, Deserialize)]
struct ApiServer {
    name: String,
}

pub async fn stations(browse: RadioBrowse, limit: usize) -> Result<Vec<RadioStation>> {
    let client = RadioClient::connect().await?;
    let limit = limit.clamp(1, 100);
    let values: Vec<ApiStation> = match browse {
        RadioBrowse::Popular => {
            client
                .get(&format!("json/stations/topclick/{limit}"), common_query())
                .await?
        }
        RadioBrowse::Search(name) => {
            let mut query = common_query();
            query.extend([
                ("name", bounded_term(&name)?),
                ("order", "clickcount".into()),
                ("reverse", "true".into()),
                ("limit", limit.to_string()),
            ]);
            client.get("json/stations/search", query).await?
        }
        RadioBrowse::Tag(tag) => {
            client
                .get_exact("json/stations/bytagexact", &tag, limit)
                .await?
        }
        RadioBrowse::Language(language) => {
            client
                .get_exact("json/stations/bylanguageexact", &language, limit)
                .await?
        }
        RadioBrowse::Country(code) => {
            client
                .get_exact(
                    "json/stations/bycountrycodeexact",
                    &code.to_ascii_uppercase(),
                    limit,
                )
                .await?
        }
        RadioBrowse::Local {
            latitude,
            longitude,
        } => {
            anyhow::ensure!(
                (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude),
                "household coordinates are outside valid bounds"
            );
            let mut query = common_query();
            query.extend([
                ("geo_lat", latitude.to_string()),
                ("geo_long", longitude.to_string()),
                ("geo_distance", "100".into()),
                ("order", "name".into()),
                ("limit", limit.to_string()),
            ]);
            client.get("json/stations/search", query).await?
        }
    };
    Ok(values.into_iter().filter_map(mapping::station).collect())
}

pub async fn facets() -> Result<RadioFacets> {
    let client = RadioClient::connect().await?;
    let query = || {
        vec![
            ("hidebroken", "true".into()),
            ("order", "stationcount".into()),
            ("reverse", "true".into()),
            ("limit", "60".into()),
        ]
    };
    let (tags, languages, countries): (Vec<ApiFacet>, Vec<ApiFacet>, Vec<ApiFacet>) = tokio::try_join!(
        client.get("json/tags", query()),
        client.get("json/languages", query()),
        client.get("json/countries", query()),
    )?;
    Ok(RadioFacets {
        tags: tags
            .into_iter()
            .filter_map(|item| mapping::facet(item, false))
            .collect(),
        languages: languages
            .into_iter()
            .filter_map(|item| mapping::facet(item, false))
            .collect(),
        countries: countries
            .into_iter()
            .filter_map(|item| mapping::facet(item, true))
            .collect(),
    })
}

pub async fn playback(id: &str) -> Result<RadioPlayback> {
    Uuid::parse_str(id).context("invalid Radio Browser station ID")?;
    let client = RadioClient::connect().await?;
    let path = exact_path("json/stations/byuuid", id, &client.base)?;
    let stations: Vec<ApiStation> = client.get_url(path, Vec::new()).await?;
    let station = stations.first().context("radio station was not found")?;
    let playback =
        mapping::playback(station).context("station does not expose supported web audio")?;
    let click_path = exact_path("json/url", id, &client.base)?;
    let _: serde_json::Value = client.get_url(click_path, Vec::new()).await?;
    Ok(playback)
}

struct RadioClient {
    http: Client,
    base: Url,
}

impl RadioClient {
    async fn connect() -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent(concat!("Haven/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("could not build Radio Browser client")?;
        let servers: Vec<ApiServer> = bounded_json(http.get(DIRECTORY).send().await?).await?;
        let base = servers
            .into_iter()
            .find_map(|server| safe_server(&server.name))
            .or_else(|| Url::parse("https://de1.api.radio-browser.info/").ok())
            .context("Radio Browser did not advertise a trusted API server")?;
        Ok(Self { http, base })
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: Vec<(&str, String)>) -> Result<T> {
        let url = self
            .base
            .join(path)
            .context("invalid Radio Browser API path")?;
        self.get_url(url, query).await
    }

    async fn get_exact<T: DeserializeOwned>(
        &self,
        prefix: &str,
        value: &str,
        limit: usize,
    ) -> Result<T> {
        let url = exact_path(prefix, &bounded_term(value)?, &self.base)?;
        let mut query = common_query();
        query.extend([
            ("order", "name".into()),
            ("reverse", "false".into()),
            ("limit", limit.to_string()),
        ]);
        self.get_url(url, query).await
    }

    async fn get_url<T: DeserializeOwned>(
        &self,
        url: Url,
        query: Vec<(&str, String)>,
    ) -> Result<T> {
        let response = self
            .http
            .get(url)
            .query(&query)
            .send()
            .await
            .context("Radio Browser request failed")?
            .error_for_status()
            .context("Radio Browser rejected the request")?;
        bounded_json(response).await
    }
}

fn common_query() -> Vec<(&'static str, String)> {
    vec![("hidebroken", "true".into())]
}

fn bounded_term(value: &str) -> Result<String> {
    let value = value.trim();
    anyhow::ensure!(
        !value.is_empty() && value.len() <= 100,
        "radio browse term is invalid"
    );
    Ok(value.to_owned())
}

fn exact_path(prefix: &str, value: &str, base: &Url) -> Result<Url> {
    let mut url = base
        .join(prefix)
        .context("invalid Radio Browser API path")?;
    url.path_segments_mut()
        .map_err(|_| anyhow::anyhow!("Radio Browser base URL cannot contain path segments"))?
        .push(value);
    Ok(url)
}

fn safe_server(name: &str) -> Option<Url> {
    let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
    if name.is_empty()
        || !name.ends_with(".api.radio-browser.info")
        || !name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-'))
    {
        return None;
    }
    Url::parse(&format!("https://{name}/")).ok()
}

async fn bounded_json<T: DeserializeOwned>(response: reqwest::Response) -> Result<T> {
    let response = response
        .error_for_status()
        .context("Radio Browser rejected the request")?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        anyhow::bail!("Radio Browser response exceeded the size limit");
    }
    let bytes = response
        .bytes()
        .await
        .context("could not read Radio Browser response")?;
    anyhow::ensure!(
        bytes.len() <= MAX_RESPONSE_BYTES,
        "Radio Browser response exceeded the size limit"
    );
    serde_json::from_slice(&bytes).context("Radio Browser returned invalid JSON")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_radio_browser_api_hosts() {
        assert!(safe_server("de1.api.radio-browser.info").is_some());
        assert!(safe_server("evil.example").is_none());
        assert!(safe_server("de1.api.radio-browser.info.evil.example").is_none());
    }

    #[test]
    fn exact_filters_are_encoded_as_single_path_segments() {
        let base = Url::parse("https://de1.api.radio-browser.info/").expect("base");
        let url = exact_path("json/stations/bytagexact", "news / talk", &base).expect("url");
        assert_eq!(
            url.as_str(),
            "https://de1.api.radio-browser.info/json/stations/bytagexact/news%20%2F%20talk"
        );
    }

    #[test]
    fn browse_terms_are_bounded() {
        assert_eq!(bounded_term(" jazz ").expect("term"), "jazz");
        assert!(bounded_term("").is_err());
        assert!(bounded_term(&"x".repeat(101)).is_err());
    }
}

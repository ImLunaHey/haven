use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_community_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let url = endpoint(target, path(target.kind))?;
    let mut request = client.get(url.clone());
    request = match target.kind {
        Openexchangerates => query(client, url, "app_id", required_token(target)?),
        AlphaVantage | Etherscan | Lastfm => query(client, url, "apikey", required_token(target)?),
        SteamOnline | Youtube => query(client, url, "key", required_token(target)?),
        Discogs | Reddit => request
            .bearer_auth(required_token(target)?)
            .header("User-Agent", "Haven/0.1 home-automation"),
        Twitch => request
            .bearer_auth(required_token(target)?)
            .header("Client-Id", target.username.trim()),
        Lichess => {
            if !target.token.trim().is_empty() {
                request = request.bearer_auth(target.token.trim());
            }
            request
        }
        Opensky => {
            if !target.username.trim().is_empty() {
                request = request.basic_auth(target.username.trim(), Some(target.password.trim()));
            }
            request
        }
        Bitcoin | Coinbase | Kraken | ChessCom | Iss | UsgsEarthquakesFeed | Gdacs => {
            request.header("User-Agent", "Haven/0.1 home-automation")
        }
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
            base_url: "https://data.example.test".into(),
            token: "token".into(),
            username: "client".into(),
            password: "secret".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_query_bearer_and_optional_basic_authentication() {
        let client = Client::new();
        let rates = build_community_request(&client, &target(ServiceKind::Openexchangerates))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(rates.url().query().unwrap().contains("app_id=token"));
        let reddit = build_community_request(&client, &target(ServiceKind::Reddit))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(reddit.headers().contains_key("authorization"));
        let opensky = build_community_request(&client, &target(ServiceKind::Opensky))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(opensky.headers().contains_key("authorization"));
    }
}

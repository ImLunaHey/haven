use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_environment_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let request = client.get(url.clone());
    let request = match target.kind {
        Ecowitt | AmbientStation => {
            url.query_pairs_mut()
                .append_pair("api_key", required_token(target)?)
                .append_pair("application_key", target.password.trim());
            client.get(url)
        }
        Airthings | Awair | Sense | Smappee => request.bearer_auth(required_token(target)?),
        Purpleair => request.header("X-API-Key", required_token(target)?),
        Airly => request.header("apikey", required_token(target)?),
        Co2signal => request.header("auth-token", required_token(target)?),
        Tibber => client
            .post(url)
            .bearer_auth(required_token(target)?)
            .json(&serde_json::json!({"query":"{viewer{homes{currentSubscription{priceInfo{current{total energy tax}}}}}}"})),
        Flume => request
            .bearer_auth(required_token(target)?)
            .header("Flume-Client-ID", target.username.trim()),
        Homewizard | Airgradient | Luftdaten | AirvisualPro => request,
        _ => return Ok(None),
    };
    Ok(Some((request, ResponseFormat::Json)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            kind,
            base_url: "https://environment.example.test".into(),
            token: "token".into(),
            username: "client".into(),
            password: "application".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_vendor_specific_environment_authentication() {
        let client = Client::new();
        let ecowitt = build_environment_request(&client, &target(ServiceKind::Ecowitt))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        let query = ecowitt.url().query().unwrap();
        assert!(query.contains("api_key=token"));
        assert!(query.contains("application_key=application"));

        let tibber = build_environment_request(&client, &target(ServiceKind::Tibber))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert_eq!(tibber.method(), reqwest::Method::POST);
        assert!(tibber.headers().contains_key("authorization"));
    }
}

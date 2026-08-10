use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_travel_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let request = client.get(url.clone());
    let request = match target.kind {
        GoogleTravelTime => {
            url.query_pairs_mut()
                .append_pair("key", required_token(target)?);
            client.get(url)
        }
        HereTravelTime => {
            url.query_pairs_mut()
                .append_pair("apiKey", required_token(target)?);
            client.get(url)
        }
        NederlandseSpoorwegen | Delijn => {
            request.header("Ocp-Apim-Subscription-Key", required_token(target)?)
        }
        TransportNsw => request.header(
            "Authorization",
            format!("apikey {}", required_token(target)?),
        ),
        UkTransport => {
            url.query_pairs_mut()
                .append_pair("app_key", required_token(target)?);
            client.get(url)
        }
        Mta => request.header("x-api-key", required_token(target)?),
        Rejseplanen | Rmvtransport => {
            url.query_pairs_mut()
                .append_pair("accessId", required_token(target)?);
            client.get(url)
        }
        Vasttrafik => request.bearer_auth(required_token(target)?),
        WazeTravelTime | SwissPublicTransport | EnturPublicTransport | LondonUnderground | Nmbs
        | IrishRailTransport | Citybikes => {
            request.header("User-Agent", "Haven/0.1 home-automation")
        }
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
            base_url: "https://travel.example.test".into(),
            token: "token".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_query_header_and_public_user_agent_strategies() {
        let client = Client::new();
        let google = build_travel_request(&client, &target(ServiceKind::GoogleTravelTime))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(google.url().query().unwrap().contains("key=token"));

        let transit = build_travel_request(&client, &target(ServiceKind::TransportNsw))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert_eq!(transit.headers()["authorization"], "apikey token");

        let citybikes = build_travel_request(&client, &target(ServiceKind::Citybikes))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(citybikes.headers().contains_key("user-agent"));
    }
}

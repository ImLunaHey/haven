use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_observability_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let mut request = client.get(url.clone());
    let format = match target.kind {
        UptimeKuma => {
            if !target.token.trim().is_empty() {
                url.query_pairs_mut()
                    .append_pair("api_key", target.token.trim());
                request = client.get(url);
            }
            ResponseFormat::Text
        }
        UptimeRobot => {
            request = client
                .post(url)
                .form(&[("api_key", required_token(target)?), ("format", "json")]);
            ResponseFormat::Json
        }
        Prometheus => ResponseFormat::Json,
        Influxdb => {
            if !target.token.trim().is_empty() {
                request = request.header("Authorization", format!("Token {}", target.token.trim()));
            }
            ResponseFormat::Json
        }
        Sentry | Cloudflare | Tailscale => {
            request = request.bearer_auth(required_token(target)?);
            ResponseFormat::Json
        }
        Opnsense => {
            request = request.basic_auth(target.username.trim(), Some(target.password.trim()));
            ResponseFormat::Json
        }
        Syncthing => {
            request = request.header("X-API-Key", required_token(target)?);
            ResponseFormat::Json
        }
        _ => return Ok(None),
    };
    Ok(Some((request, format)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            kind,
            base_url: "https://monitor.example.test".into(),
            token: "token".into(),
            username: "user".into(),
            password: "password".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_metrics_form_and_bearer_strategies() {
        let client = Client::new();
        let kuma = build_observability_request(&client, &target(ServiceKind::UptimeKuma))
            .unwrap()
            .unwrap();
        assert_eq!(kuma.1, ResponseFormat::Text);
        assert!(
            kuma.0
                .build()
                .unwrap()
                .url()
                .query()
                .unwrap()
                .contains("api_key=token")
        );
        let robot = build_observability_request(&client, &target(ServiceKind::UptimeRobot))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert_eq!(robot.method(), reqwest::Method::POST);
        let sentry = build_observability_request(&client, &target(ServiceKind::Sentry))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(sentry.headers().contains_key("authorization"));
    }
}

use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_infrastructure_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let mut request = client.get(url.clone());
    match target.kind {
        Nextcloud | Glances => {
            if !target.username.trim().is_empty() {
                request = request.basic_auth(target.username.trim(), Some(target.password.trim()));
            }
        }
        Proxmoxve => request = request.header("Authorization", required_token(target)?),
        Portainer => {
            if !target.token.trim().is_empty() {
                request = request.header("X-API-Key", target.token.trim());
            }
        }
        PiHole => {
            if !target.token.trim().is_empty() {
                url.query_pairs_mut()
                    .append_pair("auth", target.token.trim());
                request = client.get(url);
            }
        }
        Adguard => {
            request = request.basic_auth(target.username.trim(), Some(target.password.trim()))
        }
        Github => {
            request = request.header("User-Agent", "Haven-home-automation");
            if !target.token.trim().is_empty() {
                request = request.bearer_auth(target.token.trim());
            }
        }
        GitlabCi => {
            if !target.token.trim().is_empty() {
                request = request.header("PRIVATE-TOKEN", target.token.trim());
            }
        }
        _ => return Ok(None),
    }
    Ok(Some((request, ResponseFormat::Json)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            kind,
            base_url: "https://infra.example.test".into(),
            token: "token".into(),
            username: "user".into(),
            password: "password".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_optional_and_required_infrastructure_authentication() {
        let client = Client::new();
        let nextcloud = build_infrastructure_request(&client, &target(ServiceKind::Nextcloud))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(nextcloud.headers().contains_key("authorization"));
        let pihole = build_infrastructure_request(&client, &target(ServiceKind::PiHole))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(pihole.url().query().unwrap().contains("auth=token"));
        let github = build_infrastructure_request(&client, &target(ServiceKind::Github))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(github.headers().contains_key("user-agent"));
    }
}

use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_media_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let mut request = client.get(url.clone());
    match target.kind {
        Sonarr | Radarr | Lidarr => request = request.header("X-Api-Key", required_token(target)?),
        Sabnzbd => {
            url.query_pairs_mut()
                .append_pair("mode", "queue")
                .append_pair("output", "json")
                .append_pair("apikey", required_token(target)?);
            request = client.get(url);
        }
        Tautulli => {
            url.query_pairs_mut()
                .append_pair("cmd", "get_activity")
                .append_pair("apikey", required_token(target)?);
            request = client.get(url);
        }
        Octoprint => request = request.header("X-Api-Key", required_token(target)?),
        Immich => request = request.header("x-api-key", required_token(target)?),
        Emby => {
            if !target.token.trim().is_empty() {
                request = request.header("X-Emby-Token", target.token.trim());
            }
        }
        Seerr => request = request.header("X-Api-Key", required_token(target)?),
        Ombi => request = request.header("ApiKey", required_token(target)?),
        PaperlessNgx => {
            request = request.header(
                "Authorization",
                format!("Token {}", required_token(target)?),
            )
        }
        Volumio | Owntone => {}
        Plex => {
            url.query_pairs_mut()
                .append_pair("X-Plex-Token", required_token(target)?);
            request = client.get(url);
            return Ok(Some((request, ResponseFormat::PlexXml)));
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
            base_url: "https://media.example.test".into(),
            token: "token".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_media_specific_headers_queries_and_formats() {
        let client = Client::new();
        let sonarr = build_media_request(&client, &target(ServiceKind::Sonarr))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert_eq!(sonarr.headers()["x-api-key"], "token");
        let sab = build_media_request(&client, &target(ServiceKind::Sabnzbd))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(sab.url().query().unwrap().contains("mode=queue"));
        let plex = build_media_request(&client, &target(ServiceKind::Plex))
            .unwrap()
            .unwrap();
        assert_eq!(plex.1, ResponseFormat::PlexXml);
    }
}

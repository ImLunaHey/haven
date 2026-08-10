use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_personal_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let request = client.get(url.clone());
    let built = match target.kind {
        Dropbox => (
            client
                .post(url)
                .bearer_auth(required_token(target)?)
                .json(&serde_json::json!({})),
            ResponseFormat::Json,
        ),
        Notion => (
            client
                .post(url)
                .bearer_auth(required_token(target)?)
                .header("Notion-Version", "2022-06-28")
                .json(&serde_json::json!({})),
            ResponseFormat::Json,
        ),
        Nextdns => (
            request.header("X-Api-Key", required_token(target)?),
            ResponseFormat::Json,
        ),
        Duckdns => {
            url.query_pairs_mut()
                .append_pair("token", required_token(target)?);
            (client.get(url), ResponseFormat::PlainText)
        }
        Onedrive | OnedriveForBusiness | GoogleDrive | GoogleSheets | GoogleTasks | Todoist
        | Mealie | Tractive | GoogleMail | Fitbit | Withings | Dexcom | Monzo | Starlingbank => (
            request.bearer_auth(required_token(target)?),
            ResponseFormat::Json,
        ),
        _ => return Ok(None),
    };
    Ok(Some(built))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            kind,
            base_url: "https://service.example.test".into(),
            token: "token".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_family_specific_authentication() {
        let client = Client::new();
        let (dropbox, format) = build_personal_request(&client, &target(ServiceKind::Dropbox))
            .unwrap()
            .unwrap();
        let dropbox = dropbox.build().unwrap();
        assert_eq!(dropbox.method(), reqwest::Method::POST);
        assert_eq!(format, ResponseFormat::Json);
        assert!(dropbox.headers().contains_key("authorization"));

        let (duckdns, format) = build_personal_request(&client, &target(ServiceKind::Duckdns))
            .unwrap()
            .unwrap();
        assert_eq!(format, ResponseFormat::PlainText);
        assert!(
            duckdns
                .build()
                .unwrap()
                .url()
                .query()
                .unwrap()
                .contains("token=token")
        );
    }

    #[test]
    fn declines_services_owned_by_other_families() {
        assert!(
            build_personal_request(&Client::new(), &target(ServiceKind::Sonarr))
                .unwrap()
                .is_none()
        );
    }
}

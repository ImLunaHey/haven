use super::{Service, http};
use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ServiceDescription {
    #[serde(rename = "actionList", default)]
    action_list: ActionList,
}

#[derive(Debug, Default, Deserialize)]
struct ActionList {
    #[serde(rename = "action", default)]
    actions: Vec<Action>,
}

#[derive(Debug, Deserialize)]
struct Action {
    #[serde(default)]
    name: String,
}

pub(super) async fn supports_action(
    client: &reqwest::Client,
    service: &Service,
    action: &str,
) -> Result<bool> {
    let url = service
        .scpd_url
        .clone()
        .context("UPnP service has no SCPD URL")?;
    let body = http::bounded_body(client.get(url).send().await?).await?;
    parse_support(&body, action)
}

fn parse_support(body: &[u8], action: &str) -> Result<bool> {
    let description: ServiceDescription =
        quick_xml::de::from_reader(body).context("invalid UPnP service description")?;
    Ok(description
        .action_list
        .actions
        .iter()
        .any(|candidate| candidate.name.eq_ignore_ascii_case(action)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_supported_actions_without_protocol_namespace_leakage() {
        let xml = br#"<?xml version="1.0"?><scpd xmlns="urn:schemas-upnp-org:service-1-0"><actionList><action><name>GetProtocolInfo</name></action><action><name>PrepareForConnection</name></action></actionList></scpd>"#;
        assert!(parse_support(xml, "PrepareForConnection").expect("supported"));
        assert!(!parse_support(xml, "ConnectionComplete").expect("unsupported"));
    }
}

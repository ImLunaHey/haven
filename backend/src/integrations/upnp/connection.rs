use super::{UpnpDevice, soap};
use crate::DlnaResource;
use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub(super) struct SelectedResource {
    pub resource: DlnaResource,
    pub protocol_info: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProtocolInfo {
    protocol: String,
    network: String,
    content_format: String,
    additional_info: String,
}

pub(super) async fn select_resource(
    client: &reqwest::Client,
    renderer: &UpnpDevice,
    resources: &[DlnaResource],
) -> Result<SelectedResource> {
    let candidates = resources
        .iter()
        .filter_map(|resource| {
            resource_protocol(resource).map(|(protocol, raw)| (resource, protocol, raw))
        })
        .collect::<Vec<_>>();
    anyhow::ensure!(!candidates.is_empty(), "media object has no HTTP resources");
    let sinks = sink_protocols(client, renderer).await.unwrap_or_default();
    if sinks.is_empty() {
        let (resource, _, protocol_info) = &candidates[0];
        return Ok(SelectedResource {
            resource: (*resource).clone(),
            protocol_info: protocol_info.clone(),
        });
    }
    candidates
        .into_iter()
        .filter_map(|(resource, source, raw)| {
            sinks
                .iter()
                .filter_map(|sink| compatibility_score(sink, &source))
                .max()
                .map(|score| (score, resource, raw))
        })
        .max_by_key(|(score, _, _)| *score)
        .map(|(_, resource, protocol_info)| SelectedResource {
            resource: resource.clone(),
            protocol_info,
        })
        .context("renderer does not advertise a compatible media format")
}

async fn sink_protocols(
    client: &reqwest::Client,
    renderer: &UpnpDevice,
) -> Result<Vec<ProtocolInfo>> {
    let Some(service) = renderer.connection_manager_service() else {
        return Ok(Vec::new());
    };
    let values = soap::action(client, service, "GetProtocolInfo", &[]).await?;
    Ok(values
        .get("Sink")
        .into_iter()
        .flat_map(|value| value.split(','))
        .filter_map(ProtocolInfo::parse)
        .take(256)
        .collect())
}

fn resource_protocol(resource: &DlnaResource) -> Option<(ProtocolInfo, String)> {
    let url = reqwest::Url::parse(&resource.url).ok()?;
    matches!(url.scheme(), "http" | "https").then_some(())?;
    let raw = resource
        .protocol_info
        .clone()
        .filter(|value| ProtocolInfo::parse(value).is_some())
        .or_else(|| {
            resource
                .mime_type
                .as_deref()
                .filter(|value| valid_mime(value))
                .map(|mime| format!("http-get:*:{mime}:*"))
        })?;
    Some((ProtocolInfo::parse(&raw)?, raw))
}

impl ProtocolInfo {
    fn parse(value: &str) -> Option<Self> {
        if value.is_empty() || value.len() > 1024 {
            return None;
        }
        let mut parts = value.splitn(4, ':').map(str::trim);
        let protocol = parts.next()?;
        let network = parts.next()?;
        let content_format = parts.next()?;
        let additional_info = parts.next()?;
        (parts.next().is_none()
            && [protocol, network, content_format, additional_info]
                .iter()
                .all(|part| !part.is_empty()))
        .then(|| Self {
            protocol: protocol.into(),
            network: network.into(),
            content_format: content_format.into(),
            additional_info: additional_info.into(),
        })
    }
}

fn compatibility_score(sink: &ProtocolInfo, source: &ProtocolInfo) -> Option<u8> {
    let protocol = field_score(&sink.protocol, &source.protocol)?;
    let network = field_score(&sink.network, &source.network)?;
    let format = format_score(&sink.content_format, &source.content_format)?;
    let profile = profile_score(&sink.additional_info, &source.additional_info)?;
    Some(protocol + network + format + profile)
}

fn field_score(expected: &str, actual: &str) -> Option<u8> {
    if expected == "*" || actual == "*" {
        Some(1)
    } else if expected.eq_ignore_ascii_case(actual) {
        Some(4)
    } else {
        None
    }
}

fn format_score(expected: &str, actual: &str) -> Option<u8> {
    if expected == "*" || actual == "*" {
        return Some(1);
    }
    if expected.eq_ignore_ascii_case(actual) {
        return Some(6);
    }
    let expected_type = expected.strip_suffix("/*")?;
    actual
        .split_once('/')
        .filter(|(actual_type, _)| expected_type.eq_ignore_ascii_case(actual_type))
        .map(|_| 3)
}

fn profile_score(expected: &str, actual: &str) -> Option<u8> {
    let expected = dlna_profile(expected);
    let actual = dlna_profile(actual);
    match (expected, actual) {
        (Some(expected), Some(actual)) if expected.eq_ignore_ascii_case(actual) => Some(6),
        (Some(_), _) => None,
        _ => Some(1),
    }
}

fn dlna_profile(value: &str) -> Option<&str> {
    value
        .split(';')
        .find_map(|field| field.trim().strip_prefix("DLNA.ORG_PN="))
}

fn valid_mime(value: &str) -> bool {
    value.len() <= 128
        && value
            .split_once('/')
            .is_some_and(|(kind, subtype)| !kind.is_empty() && !subtype.is_empty())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'+' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resource(protocol_info: &str) -> DlnaResource {
        DlnaResource {
            url: "http://10.0.0.20/media".into(),
            protocol_info: Some(protocol_info.into()),
            mime_type: protocol_info.split(':').nth(2).map(str::to_owned),
            duration_seconds: None,
            size_bytes: None,
        }
    }

    #[test]
    fn chooses_the_most_specific_compatible_renderer_format() {
        let flac = ProtocolInfo::parse("http-get:*:audio/flac:*").expect("FLAC");
        let mp3 = ProtocolInfo::parse("http-get:*:audio/mpeg:DLNA.ORG_PN=MP3").expect("MP3");
        let sink = ProtocolInfo::parse("http-get:*:audio/mpeg:DLNA.ORG_PN=MP3").expect("sink");
        assert!(compatibility_score(&sink, &flac).is_none());
        assert!(compatibility_score(&sink, &mp3).is_some());
    }

    #[test]
    fn derives_protocol_info_only_from_safe_http_mime_resources() {
        let value = resource_protocol(&DlnaResource {
            url: "https://10.0.0.20/track.flac".into(),
            protocol_info: None,
            mime_type: Some("audio/flac".into()),
            duration_seconds: None,
            size_bytes: None,
        })
        .expect("protocol");
        assert_eq!(value.1, "http-get:*:audio/flac:*");
        let mut unsafe_resource = resource("http-get:*:audio/mpeg:*");
        unsafe_resource.url = "file:///private/media".into();
        assert!(resource_protocol(&unsafe_resource).is_none());
    }
}

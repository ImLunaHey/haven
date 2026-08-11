use super::{UpnpDevice, didl, soap};
use crate::{DlnaBrowseResult, DlnaObject, DlnaServer};
use anyhow::Result;
use std::collections::HashMap;

pub(super) fn server(device: &UpnpDevice) -> Option<DlnaServer> {
    device.content_directory_service().map(|_| DlnaServer {
        id: super::address(&device.udn),
        name: device.name.clone(),
        manufacturer: device.manufacturer.clone(),
        model: device.model.clone(),
    })
}

pub(super) async fn browse(
    client: &reqwest::Client,
    device: &UpnpDevice,
    object_id: &str,
    start: u32,
    count: u32,
) -> Result<DlnaBrowseResult> {
    anyhow::ensure!(
        !object_id.is_empty() && object_id.len() <= 512,
        "invalid DLNA object id"
    );
    let service = device
        .content_directory_service()
        .ok_or_else(|| anyhow::anyhow!("device has no ContentDirectory service"))?;
    let start = start.to_string();
    let count = count.clamp(1, 200).to_string();
    let values = soap::action(
        client,
        service,
        "Browse",
        &[
            ("ObjectID", object_id),
            ("BrowseFlag", "BrowseDirectChildren"),
            ("Filter", "*"),
            ("StartingIndex", &start),
            ("RequestedCount", &count),
            ("SortCriteria", ""),
        ],
    )
    .await?;
    let mut items = didl::parse(values.get("Result").map(String::as_str).unwrap_or_default())?;
    normalise_urls(device, &mut items);
    Ok(DlnaBrowseResult {
        server_id: super::address(&device.udn),
        object_id: object_id.into(),
        number_returned: parse_count(&values, "NumberReturned", items.len() as u32),
        total_matches: parse_count(&values, "TotalMatches", items.len() as u32),
        items,
    })
}

pub(super) async fn metadata(
    client: &reqwest::Client,
    device: &UpnpDevice,
    object_id: &str,
) -> Result<DlnaObject> {
    anyhow::ensure!(
        !object_id.is_empty() && object_id.len() <= 512,
        "invalid DLNA object id"
    );
    let service = device
        .content_directory_service()
        .ok_or_else(|| anyhow::anyhow!("device has no ContentDirectory service"))?;
    let values = soap::action(
        client,
        service,
        "Browse",
        &[
            ("ObjectID", object_id),
            ("BrowseFlag", "BrowseMetadata"),
            ("Filter", "*"),
            ("StartingIndex", "0"),
            ("RequestedCount", "1"),
            ("SortCriteria", ""),
        ],
    )
    .await?;
    let mut items = didl::parse(values.get("Result").map(String::as_str).unwrap_or_default())?;
    normalise_urls(device, &mut items);
    items
        .into_iter()
        .find(|item| item.id == object_id)
        .ok_or_else(|| anyhow::anyhow!("DLNA server did not return the requested object"))
}

fn normalise_urls(device: &UpnpDevice, items: &mut [DlnaObject]) {
    for item in items {
        item.album_art_url = item
            .album_art_url
            .take()
            .and_then(|url| safe_resource_url(device, &url));
        item.resources.retain_mut(|resource| {
            if let Some(url) = safe_resource_url(device, &resource.url) {
                resource.url = url;
                true
            } else {
                false
            }
        });
    }
}

fn safe_resource_url(device: &UpnpDevice, value: &str) -> Option<String> {
    let url = device.location.join(value).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host_str() == device.location.host_str())
        .then(|| url.to_string())
}

fn parse_count(values: &HashMap<String, String>, field: &str, fallback: u32) -> u32 {
    values
        .get(field)
        .and_then(|value| value.parse().ok())
        .unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DlnaObjectKind, DlnaResource};

    #[test]
    fn resolves_same_host_artwork_and_rejects_cross_host_resources() {
        let device = UpnpDevice {
            udn: "uuid:server".into(),
            name: "Server".into(),
            manufacturer: None,
            model: None,
            location: reqwest::Url::parse("http://10.0.0.20/root.xml").expect("url"),
            device_type: String::new(),
            services: Vec::new(),
        };
        let mut items = vec![DlnaObject {
            id: "item".into(),
            parent_id: "0".into(),
            title: "Item".into(),
            kind: DlnaObjectKind::Image,
            child_count: None,
            album_art_url: Some("/art.jpg".into()),
            creator: None,
            artist: None,
            album: None,
            resources: vec![DlnaResource {
                url: "http://10.0.0.99/private".into(),
                protocol_info: None,
                mime_type: None,
                duration_seconds: None,
                size_bytes: None,
            }],
        }];
        normalise_urls(&device, &mut items);
        assert_eq!(
            items[0].album_art_url.as_deref(),
            Some("http://10.0.0.20/art.jpg")
        );
        assert!(items[0].resources.is_empty());
    }
}

use super::{UpnpDevice, didl, soap};
use crate::{DlnaBrowseResult, DlnaObject, DlnaServer, DlnaSortOrder};
use anyhow::Result;
use std::collections::HashMap;

pub(super) fn server(device: &UpnpDevice) -> Option<DlnaServer> {
    device.content_directory_service().map(|_| DlnaServer {
        id: super::address(&device.udn),
        name: device.name.clone(),
        manufacturer: device.manufacturer.clone(),
        model: device.model.clone(),
        search_capabilities: Vec::new(),
        sort_capabilities: Vec::new(),
    })
}

pub(super) async fn server_capabilities(
    client: &reqwest::Client,
    device: &UpnpDevice,
    server: &mut DlnaServer,
) {
    let Some(service) = device.content_directory_service() else {
        return;
    };
    if let Ok(values) = soap::action(client, service, "GetSearchCapabilities", &[]).await {
        server.search_capabilities = capability_list(values.get("SearchCaps"));
    }
    if let Ok(values) = soap::action(client, service, "GetSortCapabilities", &[]).await {
        server.sort_capabilities = capability_list(values.get("SortCaps"));
    }
}

pub(super) async fn browse(
    client: &reqwest::Client,
    device: &UpnpDevice,
    object_id: &str,
    start: u32,
    count: u32,
    search: Option<&str>,
    sort: DlnaSortOrder,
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
    let sort = sort_criteria(sort);
    let search_criteria = match search {
        Some(query) => Some(server_search_criteria(client, service, query).await?),
        None => None,
    };
    let values = if let Some(criteria) = search_criteria.as_deref() {
        soap::action(
            client,
            service,
            "Search",
            &[
                ("ContainerID", object_id),
                ("SearchCriteria", criteria),
                ("Filter", "*"),
                ("StartingIndex", &start),
                ("RequestedCount", &count),
                ("SortCriteria", sort),
            ],
        )
        .await?
    } else {
        soap::action(
            client,
            service,
            "Browse",
            &[
                ("ObjectID", object_id),
                ("BrowseFlag", "BrowseDirectChildren"),
                ("Filter", "*"),
                ("StartingIndex", &start),
                ("RequestedCount", &count),
                ("SortCriteria", sort),
            ],
        )
        .await?
    };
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

fn capability_list(value: Option<&String>) -> Vec<String> {
    let mut capabilities = value
        .into_iter()
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 80)
        .take(64)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    capabilities.sort();
    capabilities.dedup();
    capabilities
}

fn sort_criteria(sort: DlnaSortOrder) -> &'static str {
    match sort {
        DlnaSortOrder::Default => "",
        DlnaSortOrder::TitleAscending => "+dc:title",
        DlnaSortOrder::TitleDescending => "-dc:title",
    }
}

async fn server_search_criteria(
    client: &reqwest::Client,
    service: &super::Service,
    query: &str,
) -> Result<String> {
    let values = soap::action(client, service, "GetSearchCapabilities", &[]).await?;
    let capabilities = capability_list(values.get("SearchCaps"));
    search_criteria(query, &capabilities)
}

fn search_criteria(query: &str, capabilities: &[String]) -> Result<String> {
    let query = query.trim();
    anyhow::ensure!(
        (2..=120).contains(&query.len()) && !query.chars().any(char::is_control),
        "invalid DLNA search query"
    );
    let escaped = query.replace('\\', "\\\\").replace('"', "\\\"");
    let supports_all = capabilities.iter().any(|capability| capability == "*");
    let criteria = ["dc:title", "upnp:artist", "upnp:album"]
        .into_iter()
        .filter(|field| supports_all || capabilities.iter().any(|capability| capability == field))
        .map(|field| format!("{field} contains \"{escaped}\""))
        .collect::<Vec<_>>();
    anyhow::ensure!(
        !criteria.is_empty(),
        "DLNA server does not advertise searchable media fields"
    );
    Ok(criteria.join(" or "))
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

    #[test]
    fn search_and_sort_criteria_are_bounded_and_escaped() {
        assert_eq!(sort_criteria(DlnaSortOrder::TitleAscending), "+dc:title");
        let criteria = search_criteria("Luna \"live\"", &["dc:title".into(), "upnp:artist".into()])
            .expect("criteria");
        assert!(criteria.contains("Luna \\\"live\\\""));
        assert!(criteria.contains("upnp:artist"));
        assert!(!criteria.contains("upnp:album"));
        assert!(search_criteria("x", &["*".into()]).is_err());
    }

    #[test]
    fn capabilities_are_trimmed_sorted_and_deduplicated() {
        assert_eq!(
            capability_list(Some(&"upnp:artist, dc:title,dc:title".into())),
            ["dc:title", "upnp:artist"]
        );
    }
}

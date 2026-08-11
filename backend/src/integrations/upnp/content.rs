use super::{UpnpDevice, soap};
use crate::{DlnaBrowseResult, DlnaObject, DlnaObjectKind, DlnaResource, DlnaServer};
use anyhow::{Context, Result};
use quick_xml::{
    Reader,
    encoding::Decoder,
    events::{BytesStart, Event},
};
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
    let mut items = parse_didl(values.get("Result").map(String::as_str).unwrap_or_default())?;
    normalise_urls(device, &mut items);
    Ok(DlnaBrowseResult {
        server_id: super::address(&device.udn),
        object_id: object_id.into(),
        number_returned: parse_count(&values, "NumberReturned", items.len() as u32),
        total_matches: parse_count(&values, "TotalMatches", items.len() as u32),
        items,
    })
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

#[derive(Default)]
struct ObjectBuilder {
    id: String,
    parent_id: String,
    title: String,
    kind: DlnaObjectKind,
    child_count: Option<u32>,
    album_art_url: Option<String>,
    creator: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    resources: Vec<DlnaResource>,
}

impl ObjectBuilder {
    fn finish(self) -> Option<DlnaObject> {
        (!self.id.is_empty()).then_some(DlnaObject {
            id: self.id,
            parent_id: self.parent_id,
            title: if self.title.is_empty() {
                "Untitled".into()
            } else {
                self.title
            },
            kind: self.kind,
            child_count: self.child_count,
            album_art_url: self.album_art_url,
            creator: self.creator,
            artist: self.artist,
            album: self.album,
            resources: self.resources,
        })
    }
}

pub(super) fn parse_didl(xml: &str) -> Result<Vec<DlnaObject>> {
    if xml.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut output = Vec::new();
    let mut current = None::<ObjectBuilder>;
    let mut field = None::<String>;
    let mut resource = None::<DlnaResource>;
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                let name = local_name(&start);
                match name.as_str() {
                    "container" | "item" => {
                        current = Some(start_object(&start, reader.decoder(), name == "container")?)
                    }
                    "res" if current.is_some() => {
                        resource = Some(start_resource(&start, reader.decoder())?)
                    }
                    _ if current.is_some() => field = Some(name),
                    _ => {}
                }
            }
            Ok(Event::Text(text)) => {
                let value = quick_xml::escape::unescape(&text.decode()?)?.into_owned();
                if let Some(resource) = resource.as_mut() {
                    resource.url.push_str(value.trim());
                } else if let (Some(builder), Some(field)) = (current.as_mut(), field.as_deref()) {
                    set_field(builder, field, value.trim());
                }
            }
            Ok(Event::End(end)) => {
                match String::from_utf8_lossy(end.local_name().as_ref()).as_ref() {
                    "res" => {
                        if let (Some(builder), Some(resource)) = (current.as_mut(), resource.take())
                            && !resource.url.is_empty()
                        {
                            builder.resources.push(resource);
                        }
                    }
                    "container" | "item" => {
                        if let Some(item) = current.take().and_then(ObjectBuilder::finish) {
                            output.push(item);
                        }
                    }
                    _ => field = None,
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid DIDL-Lite response"),
        }
    }
    Ok(output)
}

fn start_object(
    start: &BytesStart<'_>,
    decoder: Decoder,
    container: bool,
) -> Result<ObjectBuilder> {
    let attributes = attributes(start, decoder)?;
    Ok(ObjectBuilder {
        id: attributes.get("id").cloned().unwrap_or_default(),
        parent_id: attributes.get("parentID").cloned().unwrap_or_default(),
        child_count: attributes
            .get("childCount")
            .and_then(|value| value.parse().ok()),
        kind: if container {
            DlnaObjectKind::Container
        } else {
            DlnaObjectKind::Other
        },
        ..ObjectBuilder::default()
    })
}

fn start_resource(start: &BytesStart<'_>, decoder: Decoder) -> Result<DlnaResource> {
    let attributes = attributes(start, decoder)?;
    let protocol_info = attributes.get("protocolInfo").cloned();
    Ok(DlnaResource {
        url: String::new(),
        mime_type: protocol_info
            .as_deref()
            .and_then(|value| value.split(':').nth(2))
            .filter(|value| !value.is_empty() && *value != "*")
            .map(str::to_owned),
        protocol_info,
        duration_seconds: attributes
            .get("duration")
            .and_then(|value| duration_seconds(value)),
        size_bytes: attributes.get("size").and_then(|value| value.parse().ok()),
    })
}

fn attributes(start: &BytesStart<'_>, decoder: Decoder) -> Result<HashMap<String, String>> {
    start
        .attributes()
        .with_checks(false)
        .map(|attribute| {
            let attribute = attribute?;
            let name = String::from_utf8_lossy(attribute.key.local_name().as_ref()).into_owned();
            let value = attribute.decode_and_unescape_value(decoder)?.into_owned();
            Ok((name, value))
        })
        .collect()
}

fn set_field(builder: &mut ObjectBuilder, field: &str, value: &str) {
    if value.is_empty() {
        return;
    }
    match field {
        "title" => builder.title = value.into(),
        "creator" => builder.creator = Some(value.into()),
        "artist" => builder.artist = Some(value.into()),
        "album" => builder.album = Some(value.into()),
        "albumArtURI" => builder.album_art_url = Some(value.into()),
        "class" if builder.kind != DlnaObjectKind::Container => builder.kind = class_kind(value),
        _ => {}
    }
}

fn class_kind(value: &str) -> DlnaObjectKind {
    if value.contains("videoItem") {
        DlnaObjectKind::Video
    } else if value.contains("audioItem") {
        DlnaObjectKind::Audio
    } else if value.contains("imageItem") {
        DlnaObjectKind::Image
    } else {
        DlnaObjectKind::Other
    }
}

fn duration_seconds(value: &str) -> Option<f64> {
    let values = value
        .split(':')
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    (values.len() == 3 && values.iter().all(|value| value.is_finite()))
        .then_some(values[0] * 3600.0 + values[1] * 60.0 + values[2])
}

fn local_name(start: &BytesStart<'_>) -> String {
    String::from_utf8_lossy(start.local_name().as_ref()).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_containers_and_typed_media_resources() {
        let items = parse_didl(r#"<DIDL-Lite xmlns:dc="urn:dc" xmlns:upnp="urn:upnp"><container id="music" parentID="0" childCount="4"><dc:title>Music</dc:title><upnp:class>object.container</upnp:class></container><item id="track" parentID="music"><dc:title>Midnight</dc:title><upnp:artist>Luna</upnp:artist><upnp:class>object.item.audioItem.musicTrack</upnp:class><res protocolInfo="http-get:*:audio/flac:*" duration="00:03:42.500" size="1234">http://10.0.0.20/track.flac</res></item></DIDL-Lite>"#).expect("DIDL");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].kind, DlnaObjectKind::Container);
        assert_eq!(items[0].child_count, Some(4));
        assert_eq!(items[1].kind, DlnaObjectKind::Audio);
        assert_eq!(items[1].artist.as_deref(), Some("Luna"));
        assert_eq!(
            items[1].resources[0].mime_type.as_deref(),
            Some("audio/flac")
        );
        assert_eq!(items[1].resources[0].duration_seconds, Some(222.5));
    }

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

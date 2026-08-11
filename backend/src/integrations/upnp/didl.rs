use crate::{DlnaObject, DlnaObjectKind, DlnaResource};
use anyhow::{Context, Result};
use quick_xml::{
    Reader,
    encoding::Decoder,
    events::{BytesStart, Event},
};
use std::collections::HashMap;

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

pub(super) fn parse(xml: &str) -> Result<Vec<DlnaObject>> {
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
            Ok(Event::DocType(_)) => anyhow::bail!("DIDL-Lite cannot contain a document type"),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid DIDL-Lite response"),
        }
    }
    Ok(output)
}

pub(super) fn metadata(
    object: &DlnaObject,
    resource: &DlnaResource,
    protocol_info: &str,
) -> Result<String> {
    anyhow::ensure!(
        object.kind != DlnaObjectKind::Container,
        "cannot play a container"
    );
    let mut fields = format!("<dc:title>{}</dc:title>", escaped(&object.title));
    push_optional(&mut fields, "dc:creator", object.creator.as_deref());
    push_optional(&mut fields, "upnp:artist", object.artist.as_deref());
    push_optional(&mut fields, "upnp:album", object.album.as_deref());
    push_optional(
        &mut fields,
        "upnp:albumArtURI",
        object.album_art_url.as_deref(),
    );
    fields.push_str(&format!(
        "<upnp:class>{}</upnp:class>",
        object_class(object.kind)
    ));
    let mut attributes = format!(" protocolInfo=\"{}\"", escaped(protocol_info));
    if let Some(duration) = resource.duration_seconds.filter(|value| value.is_finite()) {
        attributes.push_str(&format!(" duration=\"{}\"", format_duration(duration)));
    }
    if let Some(size) = resource.size_bytes {
        attributes.push_str(&format!(" size=\"{size}\""));
    }
    fields.push_str(&format!(
        "<res{attributes}>{}</res>",
        escaped(&resource.url)
    ));
    let metadata = format!(
        "<DIDL-Lite xmlns=\"urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:upnp=\"urn:schemas-upnp-org:metadata-1-0/upnp/\"><item id=\"{}\" parentID=\"{}\" restricted=\"1\">{fields}</item></DIDL-Lite>",
        escaped(&object.id),
        escaped(&object.parent_id),
    );
    anyhow::ensure!(
        metadata.len() <= 64 * 1024,
        "DIDL-Lite metadata is too large"
    );
    Ok(metadata)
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

fn object_class(kind: DlnaObjectKind) -> &'static str {
    match kind {
        DlnaObjectKind::Audio => "object.item.audioItem",
        DlnaObjectKind::Video => "object.item.videoItem",
        DlnaObjectKind::Image => "object.item.imageItem.photo",
        DlnaObjectKind::Other => "object.item",
        DlnaObjectKind::Container => "object.container",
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

fn format_duration(seconds: f64) -> String {
    let seconds = seconds.max(0.0);
    let hours = (seconds / 3600.0).floor() as u64;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u64;
    let seconds = seconds % 60.0;
    format!("{hours:02}:{minutes:02}:{seconds:06.3}")
}

fn push_optional(output: &mut String, element: &str, value: Option<&str>) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        output.push_str(&format!("<{element}>{}</{element}>", escaped(value)));
    }
}

fn escaped(value: &str) -> String {
    quick_xml::escape::escape(value).into_owned()
}

fn local_name(start: &BytesStart<'_>) -> String {
    String::from_utf8_lossy(start.local_name().as_ref()).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_containers_and_typed_media_resources() {
        let items = parse(r#"<DIDL-Lite xmlns:dc="urn:dc" xmlns:upnp="urn:upnp"><container id="music" parentID="0" childCount="4"><dc:title>Music</dc:title><upnp:class>object.container</upnp:class></container><item id="track" parentID="music"><dc:title>Midnight</dc:title><upnp:artist>Luna</upnp:artist><upnp:class>object.item.audioItem.musicTrack</upnp:class><res protocolInfo="http-get:*:audio/flac:*" duration="00:03:42.500" size="1234">http://10.0.0.20/track.flac</res></item></DIDL-Lite>"#).expect("DIDL");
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
    fn authors_bounded_escaped_renderer_metadata() {
        let object = DlnaObject {
            id: "track&1".into(),
            parent_id: "music".into(),
            title: "Night <Drive>".into(),
            kind: DlnaObjectKind::Audio,
            child_count: None,
            album_art_url: Some("http://10.0.0.20/art?a=1&b=2".into()),
            creator: Some("Luna".into()),
            artist: Some("Luna & Co".into()),
            album: Some("Home".into()),
            resources: Vec::new(),
        };
        let resource = DlnaResource {
            url: "http://10.0.0.20/track?a=1&b=2".into(),
            protocol_info: Some("http-get:*:audio/flac:*".into()),
            mime_type: Some("audio/flac".into()),
            duration_seconds: Some(222.5),
            size_bytes: Some(1234),
        };
        let value = metadata(&object, &resource, "http-get:*:audio/flac:*").expect("metadata");
        assert!(value.contains("id=\"track&amp;1\""));
        assert!(value.contains("Night &lt;Drive&gt;"));
        assert!(value.contains("duration=\"00:03:42.500\""));
        assert!(value.contains("<upnp:class>object.item.audioItem</upnp:class>"));
    }
}

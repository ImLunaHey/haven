use crate::integrations::upnp;
use anyhow::{Context, Result};
use quick_xml::{Reader, events::Event};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SonosFavorite {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub uri: String,
    pub metadata: String,
    pub artwork_url: Option<reqwest::Url>,
}

#[derive(Default)]
struct Builder {
    id: String,
    title: String,
    subtitle: Option<String>,
    uri: String,
    metadata: String,
    artwork: Option<String>,
}

pub async fn list_favorites(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
) -> Result<Vec<SonosFavorite>> {
    let service = device
        .content_directory_service()
        .context("Sonos player has no ContentDirectory service")?;
    let values = upnp::soap_action(
        client,
        service,
        "Browse",
        &[
            ("ObjectID", "FV:2"),
            ("BrowseFlag", "BrowseDirectChildren"),
            ("Filter", "*"),
            ("StartingIndex", "0"),
            ("RequestedCount", "200"),
            ("SortCriteria", "+dc:title"),
        ],
    )
    .await?;
    parse(
        values.get("Result").map(String::as_str).unwrap_or_default(),
        &device.location,
    )
}

fn parse(xml: &str, location: &reqwest::Url) -> Result<Vec<SonosFavorite>> {
    anyhow::ensure!(xml.len() <= 1024 * 1024, "Sonos favourites are too large");
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut output = Vec::new();
    let mut item = None::<Builder>;
    let mut field = None::<String>;
    loop {
        match reader
            .read_event()
            .context("invalid Sonos favourites XML")?
        {
            Event::Start(start) if start.local_name().as_ref() == b"item" => {
                let id = start
                    .attributes()
                    .with_checks(false)
                    .find_map(|attribute| match attribute {
                        Ok(attribute) if attribute.key.local_name().as_ref() == b"id" => Some(
                            attribute
                                .decode_and_unescape_value(reader.decoder())
                                .map(|value| value.into_owned())
                                .context("invalid Sonos favourite id"),
                        ),
                        Ok(_) => None,
                        Err(error) => Some(Err(error.into())),
                    })
                    .transpose()?
                    .unwrap_or_default();
                item = Some(Builder {
                    id,
                    ..Builder::default()
                });
            }
            Event::Start(start) if item.is_some() => {
                field = Some(String::from_utf8_lossy(start.local_name().as_ref()).into_owned());
            }
            Event::Text(text) if item.is_some() => {
                let value = quick_xml::escape::unescape(&text.decode()?)?.into_owned();
                if let Some(item) = item.as_mut() {
                    set_field(item, field.as_deref(), &value);
                }
            }
            Event::CData(text) if item.is_some() => {
                let value = text.decode()?.into_owned();
                if let Some(item) = item.as_mut() {
                    set_field(item, field.as_deref(), &value);
                }
            }
            Event::GeneralRef(reference) if item.is_some() => {
                let encoded = format!("&{};", reference.decode()?);
                let value = quick_xml::escape::unescape(&encoded)?.into_owned();
                if let Some(item) = item.as_mut() {
                    set_field(item, field.as_deref(), &value);
                }
            }
            Event::End(end) if end.local_name().as_ref() == b"item" => {
                if let Some(favorite) = item.take().and_then(|item| finish(item, location)) {
                    output.push(favorite);
                    anyhow::ensure!(output.len() <= 200, "too many Sonos favourites");
                }
                field = None;
            }
            Event::End(_) => field = None,
            Event::DocType(_) => anyhow::bail!("Sonos favourites cannot contain a document type"),
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(output)
}

fn set_field(item: &mut Builder, field: Option<&str>, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }
    match field {
        Some("title") => item.title = value.into(),
        Some("description") | Some("creator") => item.subtitle = Some(value.into()),
        Some("res") => item.uri.push_str(value),
        Some("resMD") => item.metadata.push_str(value),
        Some("albumArtURI") => item.artwork = Some(value.into()),
        _ => {}
    }
}

fn finish(item: Builder, location: &reqwest::Url) -> Option<SonosFavorite> {
    let valid = !item.id.is_empty()
        && item.id.len() <= 512
        && !item.title.is_empty()
        && item.title.len() <= 512
        && item.uri.len() <= 4_096
        && item.metadata.len() <= 64 * 1024
        && !item.uri.chars().any(char::is_control)
        && !item.metadata.contains("<!DOCTYPE")
        && supported_uri(&item.uri);
    valid.then(|| SonosFavorite {
        id: item.id,
        title: item.title,
        subtitle: item.subtitle.filter(|value| value.len() <= 512),
        uri: item.uri,
        metadata: item.metadata,
        artwork_url: item
            .artwork
            .and_then(|value| safe_artwork(location, &value)),
    })
}

fn supported_uri(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        matches!(
            url.scheme(),
            "http"
                | "https"
                | "x-rincon"
                | "x-rincon-queue"
                | "x-rincon-cpcontainer"
                | "x-rincon-playlist"
                | "x-sonosapi-stream"
                | "x-sonosapi-radio"
                | "x-file-cifs"
        )
    })
}

fn safe_artwork(location: &reqwest::Url, value: &str) -> Option<reqwest::Url> {
    let url = location.join(value).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && (url.host_str() == location.host_str() || url.scheme() == "https"))
        .then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bounded_favourites_with_private_playback_metadata() {
        let location = reqwest::Url::parse("http://10.0.0.20:1400/xml/device.xml").expect("url");
        let items = parse(
            r#"<DIDL-Lite xmlns:dc="urn:dc" xmlns:upnp="urn:upnp" xmlns:r="urn:schemas-rinconnetworks-com:metadata-1-0/"><item id="FV:2/1"><dc:title>Morning mix</dc:title><r:description>Apple Music</r:description><upnp:albumArtURI>/getaa?s=1</upnp:albumArtURI><res>x-rincon-cpcontainer:1006206calbum%3a1</res><r:resMD>&lt;DIDL-Lite&gt;private&lt;/DIDL-Lite&gt;</r:resMD></item></DIDL-Lite>"#,
            &location,
        )
        .expect("favourites");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Morning mix");
        assert_eq!(items[0].subtitle.as_deref(), Some("Apple Music"));
        assert_eq!(items[0].metadata, "<DIDL-Lite>private</DIDL-Lite>");
        assert_eq!(
            items[0].artwork_url.as_ref().map(reqwest::Url::as_str),
            Some("http://10.0.0.20:1400/getaa?s=1")
        );
    }

    #[test]
    fn rejects_unsafe_or_unbounded_favourite_payloads() {
        let location = reqwest::Url::parse("http://10.0.0.20/root.xml").expect("url");
        assert!(
            parse(
                r#"<DIDL-Lite><item id="FV:2/1"><title>Bad</title><res>file:///etc/passwd</res></item></DIDL-Lite>"#,
                &location,
            )
            .expect("parse")
            .is_empty()
        );
        assert!(parse("<!DOCTYPE foo><DIDL-Lite/>", &location).is_err());
    }
}

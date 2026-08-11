use crate::{RadioFacet, RadioPlayback, RadioStation};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct ApiStation {
    pub(super) stationuuid: String,
    pub(super) name: String,
    pub(super) url_resolved: String,
    #[serde(default)]
    pub(super) homepage: String,
    #[serde(default)]
    pub(super) favicon: String,
    #[serde(default)]
    pub(super) tags: String,
    #[serde(default)]
    pub(super) country: String,
    #[serde(default)]
    pub(super) countrycode: String,
    #[serde(default)]
    pub(super) language: String,
    #[serde(default)]
    pub(super) codec: String,
    #[serde(default)]
    pub(super) bitrate: u32,
    #[serde(default)]
    pub(super) votes: u32,
    #[serde(default)]
    pub(super) clickcount: u32,
}

#[derive(Debug, Deserialize)]
pub(super) struct ApiFacet {
    pub(super) name: String,
    #[serde(default)]
    pub(super) stationcount: u32,
    #[serde(default)]
    pub(super) iso_3166_1: String,
}

pub(super) fn station(value: ApiStation) -> Option<RadioStation> {
    let name = value.name.trim();
    let codec = value.codec.trim().to_ascii_uppercase();
    if name.is_empty() || codec == "UNKNOWN" || mime_type(&codec, &value.url_resolved).is_none() {
        return None;
    }
    Some(RadioStation {
        id: value.stationuuid,
        name: name.into(),
        homepage: safe_url(&value.homepage),
        artwork_url: safe_url(&value.favicon),
        tags: value
            .tags
            .split(',')
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .take(8)
            .map(str::to_owned)
            .collect(),
        country: optional_text(&value.country),
        country_code: optional_text(&value.countrycode),
        language: optional_text(&value.language),
        codec,
        bitrate_kbps: (value.bitrate > 0).then_some(value.bitrate),
        votes: value.votes,
        click_count: value.clickcount,
    })
}

pub(super) fn facet(value: ApiFacet, country: bool) -> Option<RadioFacet> {
    let label = value.name.trim();
    if label.is_empty() {
        return None;
    }
    let facet_value = if country && !value.iso_3166_1.trim().is_empty() {
        value.iso_3166_1.trim().to_ascii_uppercase()
    } else {
        label.to_ascii_lowercase()
    };
    Some(RadioFacet {
        value: facet_value,
        label: title_case(label),
        station_count: value.stationcount,
    })
}

pub(super) fn playback(value: &ApiStation) -> Option<RadioPlayback> {
    let url = safe_url(&value.url_resolved)?;
    let mime_type = mime_type(&value.codec, &url)?.into();
    Some(RadioPlayback { url, mime_type })
}

fn mime_type(codec: &str, url: &str) -> Option<&'static str> {
    match codec.trim().to_ascii_uppercase().as_str() {
        "MP3" => Some("audio/mpeg"),
        "AAC" | "AAC+" => Some("audio/aac"),
        "OGG" | "OPUS" => Some("application/ogg"),
        "FLAC" => Some("audio/flac"),
        _ if url.to_ascii_lowercase().contains(".m3u8") => Some("application/x-mpegurl"),
        _ => None,
    }
}

fn safe_url(value: &str) -> Option<String> {
    let value = value.trim();
    (value.len() <= 2048
        && reqwest::Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https")))
    .then(|| value.to_owned())
}

fn optional_text(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn title_case(value: &str) -> String {
    value
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> ApiStation {
        ApiStation {
            stationuuid: "station-id".into(),
            name: "  Radio Haven ".into(),
            url_resolved: "https://radio.example/live.mp3".into(),
            homepage: "javascript:alert(1)".into(),
            favicon: "https://radio.example/art.png".into(),
            tags: "ambient, electronic, ambient".into(),
            country: "United Kingdom".into(),
            countrycode: "GB".into(),
            language: "english".into(),
            codec: "MP3".into(),
            bitrate: 192,
            votes: 42,
            clickcount: 900,
        }
    }

    #[test]
    fn maps_supported_station_metadata_without_unsafe_urls() {
        let station = station(example()).expect("supported station");
        assert_eq!(station.name, "Radio Haven");
        assert_eq!(station.tags, ["ambient", "electronic", "ambient"]);
        assert_eq!(station.homepage, None);
        assert_eq!(station.bitrate_kbps, Some(192));
    }

    #[test]
    fn resolves_only_supported_web_audio() {
        let value = example();
        assert_eq!(playback(&value).expect("playback").mime_type, "audio/mpeg");
        let mut unsafe_value = example();
        unsafe_value.url_resolved = "file:///private/radio.mp3".into();
        assert!(playback(&unsafe_value).is_none());
        let mut unknown = example();
        unknown.codec = "UNKNOWN".into();
        assert!(station(unknown).is_none());
    }

    #[test]
    fn countries_use_stable_iso_codes() {
        let item = facet(
            ApiFacet {
                name: "united kingdom".into(),
                stationcount: 100,
                iso_3166_1: "gb".into(),
            },
            true,
        )
        .expect("country");
        assert_eq!(item.value, "GB");
        assert_eq!(item.label, "United Kingdom");
    }
}

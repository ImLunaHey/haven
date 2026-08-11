use super::{ServiceClient, xml};
use anyhow::{Context, Result};
use quick_xml::{
    Reader,
    encoding::Decoder,
    events::{BytesStart, Event},
};
use reqwest::Url;
use std::collections::HashMap;

const MEDIA_NAMESPACE: &str = "http://www.onvif.org/ver10/media/wsdl";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaVersion {
    One,
    Two,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaProfile {
    pub token: String,
    pub name: String,
    pub encoding: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub frame_rate: Option<u16>,
    pub video_source_token: Option<String>,
    pub audio_source_token: Option<String>,
    pub audio_output_token: Option<String>,
    pub audio_encoding: Option<String>,
    pub ptz_configuration_token: Option<String>,
}

pub async fn profiles(client: &ServiceClient, endpoint: &Url) -> Result<Vec<MediaProfile>> {
    let response = client
        .action(
            endpoint,
            &format!("{MEDIA_NAMESPACE}/GetProfiles"),
            &format!("<trt:GetProfiles xmlns:trt=\"{MEDIA_NAMESPACE}\" />"),
        )
        .await?;
    parse_profiles(&response, MediaVersion::One)
}

pub async fn snapshot_uri(
    client: &ServiceClient,
    endpoint: &Url,
    profile_token: &str,
) -> Result<Url> {
    media_uri(client, endpoint, profile_token, true).await
}

pub async fn stream_uri(
    client: &ServiceClient,
    endpoint: &Url,
    profile_token: &str,
) -> Result<Url> {
    media_uri(client, endpoint, profile_token, false).await
}

async fn media_uri(
    client: &ServiceClient,
    endpoint: &Url,
    profile_token: &str,
    snapshot: bool,
) -> Result<Url> {
    validate_profile_token(profile_token)?;
    let token = quick_xml::escape::escape(profile_token);
    let (action, body) = if snapshot {
        (
            "GetSnapshotUri",
            format!(
                "<trt:GetSnapshotUri xmlns:trt=\"{MEDIA_NAMESPACE}\"><trt:ProfileToken>{token}</trt:ProfileToken></trt:GetSnapshotUri>"
            ),
        )
    } else {
        (
            "GetStreamUri",
            format!(
                "<trt:GetStreamUri xmlns:trt=\"{MEDIA_NAMESPACE}\"><trt:StreamSetup><tt:Stream xmlns:tt=\"http://www.onvif.org/ver10/schema\">RTP-Unicast</tt:Stream><tt:Transport xmlns:tt=\"http://www.onvif.org/ver10/schema\"><tt:Protocol>RTSP</tt:Protocol></tt:Transport></trt:StreamSetup><trt:ProfileToken>{token}</trt:ProfileToken></trt:GetStreamUri>"
            ),
        )
    };
    let response = client
        .action(endpoint, &format!("{MEDIA_NAMESPACE}/{action}"), &body)
        .await?;
    parse_media_uri(&response, endpoint, snapshot)
}

pub(super) fn parse_media_uri(response: &str, endpoint: &Url, snapshot: bool) -> Result<Url> {
    let values = xml::elements(response, 2 * 1024 * 1024)?;
    let uri = xml::first_text(&values, "Uri").context("ONVIF media response has no URI")?;
    let uri = Url::parse(uri).context("ONVIF media response returned an invalid URI")?;
    if snapshot {
        anyhow::ensure!(
            matches!(uri.scheme(), "http" | "https"),
            "ONVIF snapshot URI is not HTTP(S)"
        );
    } else {
        anyhow::ensure!(
            matches!(uri.scheme(), "rtsp" | "rtsps"),
            "ONVIF stream URI is not RTSP(S)"
        );
    }
    anyhow::ensure!(
        uri.host_str() == endpoint.host_str(),
        "ONVIF media URI escaped the camera host"
    );
    Ok(uri)
}

pub(super) fn validate_profile_token(profile_token: &str) -> Result<()> {
    anyhow::ensure!(
        !profile_token.is_empty()
            && profile_token.len() <= 256
            && !profile_token.contains(['\0', '\r', '\n']),
        "invalid ONVIF profile token"
    );
    Ok(())
}

pub(super) fn parse_profiles(xml: &str, version: MediaVersion) -> Result<Vec<MediaProfile>> {
    anyhow::ensure!(
        xml.len() <= 2 * 1024 * 1024,
        "ONVIF profile response is too large"
    );
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut profiles = Vec::new();
    let mut current = None::<MediaProfile>;
    let mut path = Vec::<String>::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                let name = local_name(&start);
                if name == "Profiles" {
                    let attributes = attributes(&start, reader.decoder())?;
                    current = Some(MediaProfile {
                        token: attributes.get("token").cloned().unwrap_or_default(),
                        ..MediaProfile::default()
                    });
                }
                set_configuration_token(&mut current, version, &name, &start, reader.decoder())?;
                path.push(name);
            }
            Ok(Event::Empty(start)) => {
                let name = local_name(&start);
                set_configuration_token(&mut current, version, &name, &start, reader.decoder())?;
            }
            Ok(Event::Text(text)) => {
                if let Some(profile) = current.as_mut() {
                    let value = text.decode()?.into_owned();
                    apply_profile_text(profile, version, &path, &value);
                }
            }
            Ok(Event::End(end)) => {
                let name = String::from_utf8_lossy(end.local_name().as_ref()).into_owned();
                if name == "Profiles"
                    && let Some(mut profile) = current.take()
                    && !profile.token.is_empty()
                {
                    profile.name = profile.name.trim().to_owned();
                    profiles.push(profile);
                }
                path.pop();
            }
            Ok(Event::GeneralRef(reference)) => {
                if let Some(profile) = current.as_mut()
                    && path.last().is_some_and(|name| name == "Name")
                {
                    profile.name.push_str(&xml::reference_text(&reference)?);
                }
            }
            Ok(Event::DocType(_)) => anyhow::bail!("ONVIF profile XML cannot contain a doctype"),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid ONVIF profile XML"),
        }
    }
    Ok(profiles.into_iter().take(32).collect())
}

fn apply_profile_text(
    profile: &mut MediaProfile,
    version: MediaVersion,
    path: &[String],
    value: &str,
) {
    match path.last().map(String::as_str) {
        Some("Name")
            if path
                .iter()
                .rev()
                .nth(1)
                .is_some_and(|parent| parent == "Profiles") =>
        {
            profile.name.push_str(value)
        }
        Some("SourceToken") if path.iter().any(|name| name == video_source_name(version)) => {
            profile.video_source_token = bounded_token(value)
        }
        Some("Encoding") if in_audio_encoder(path) => {
            profile.audio_encoding = Some(value.trim().to_owned())
        }
        Some("Encoding") => profile.encoding = Some(value.trim().to_owned()),
        Some("Width") => profile.width = bounded_dimension(value),
        Some("Height") => profile.height = bounded_dimension(value),
        Some("FrameRateLimit") => profile.frame_rate = bounded_frame_rate(value),
        _ => {}
    }
}

fn set_configuration_token(
    current: &mut Option<MediaProfile>,
    version: MediaVersion,
    name: &str,
    start: &BytesStart<'_>,
    decoder: Decoder,
) -> Result<()> {
    let Some(profile) = current.as_mut() else {
        return Ok(());
    };
    let token =
        || -> Result<Option<String>> { Ok(attributes(start, decoder)?.get("token").cloned()) };
    match (version, name) {
        (MediaVersion::One, "VideoSourceConfiguration") | (MediaVersion::Two, "VideoSource") => {
            profile.video_source_token = token()?
        }
        (MediaVersion::One, "AudioSourceConfiguration") | (MediaVersion::Two, "AudioSource") => {
            profile.audio_source_token = token()?
        }
        (MediaVersion::One, "AudioOutputConfiguration") | (MediaVersion::Two, "AudioOutput") => {
            profile.audio_output_token = token()?
        }
        (MediaVersion::One, "PTZConfiguration") | (MediaVersion::Two, "PTZ") => {
            profile.ptz_configuration_token = token()?
        }
        _ => {}
    }
    Ok(())
}

fn video_source_name(version: MediaVersion) -> &'static str {
    match version {
        MediaVersion::One => "VideoSourceConfiguration",
        MediaVersion::Two => "VideoSource",
    }
}

fn in_audio_encoder(path: &[String]) -> bool {
    path.iter()
        .any(|name| matches!(name.as_str(), "AudioEncoderConfiguration" | "AudioEncoder"))
}

fn bounded_token(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty() && value.len() <= 256 && !value.contains(['\0', '\r', '\n']))
        .then(|| value.to_owned())
}

fn bounded_dimension(value: &str) -> Option<u32> {
    value
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|value| (1..=65_535).contains(value))
}

fn bounded_frame_rate(value: &str) -> Option<u16> {
    let value = value.trim().parse::<f32>().ok()?;
    (value.is_finite() && (0.1..=1_000.0).contains(&value)).then(|| value.round() as u16)
}

fn attributes(start: &BytesStart<'_>, decoder: Decoder) -> Result<HashMap<String, String>> {
    start
        .attributes()
        .with_checks(false)
        .map(|attribute| {
            let attribute = attribute?;
            Ok((
                String::from_utf8_lossy(attribute.key.local_name().as_ref()).into_owned(),
                attribute.decode_and_unescape_value(decoder)?.into_owned(),
            ))
        })
        .collect()
}

fn local_name(start: &BytesStart<'_>) -> String {
    String::from_utf8_lossy(start.local_name().as_ref()).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_profiles_with_video_and_ptz_identity() {
        let profiles = parse_profiles(r#"<Envelope><Body><GetProfilesResponse><Profiles token="main"><Name>Main</Name><VideoSourceConfiguration token="source-config"><SourceToken>source-1</SourceToken></VideoSourceConfiguration><VideoEncoderConfiguration><Encoding>H264</Encoding><Resolution><Width>1920</Width><Height>1080</Height></Resolution><RateControl><FrameRateLimit>25.0</FrameRateLimit></RateControl></VideoEncoderConfiguration><AudioSourceConfiguration token="mic-1" /><AudioEncoderConfiguration><Encoding>AAC</Encoding></AudioEncoderConfiguration><AudioOutputConfiguration token="speaker-1" /><PTZConfiguration token="ptz-1" /></Profiles><Profiles token="sub"><Name>Sub</Name><VideoEncoderConfiguration><Encoding>H264</Encoding><Resolution><Width>640</Width><Height>360</Height></Resolution></VideoEncoderConfiguration></Profiles></GetProfilesResponse></Body></Envelope>"#, MediaVersion::One).expect("profiles");
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].name, "Main");
        assert_eq!(profiles[0].width, Some(1920));
        assert_eq!(profiles[0].video_source_token.as_deref(), Some("source-1"));
        assert_eq!(profiles[0].frame_rate, Some(25));
        assert_eq!(profiles[0].audio_source_token.as_deref(), Some("mic-1"));
        assert_eq!(profiles[0].audio_encoding.as_deref(), Some("AAC"));
        assert_eq!(profiles[0].audio_output_token.as_deref(), Some("speaker-1"));
        assert_eq!(
            profiles[0].ptz_configuration_token.as_deref(),
            Some("ptz-1")
        );
    }
}

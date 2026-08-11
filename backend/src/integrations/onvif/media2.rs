use super::{ServiceClient, media};
use anyhow::Result;
use reqwest::Url;

const MEDIA2_NAMESPACE: &str = "http://www.onvif.org/ver20/media/wsdl";

pub async fn profiles(client: &ServiceClient, endpoint: &Url) -> Result<Vec<media::MediaProfile>> {
    let response = client
        .action(
            endpoint,
            &format!("{MEDIA2_NAMESPACE}/GetProfiles"),
            &profiles_body(),
        )
        .await?;
    media::parse_profiles(&response, media::MediaVersion::Two)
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
    let (action, body) = media_uri_body(profile_token, snapshot)?;
    let response = client
        .action(endpoint, &format!("{MEDIA2_NAMESPACE}/{action}"), &body)
        .await?;
    media::parse_media_uri(&response, endpoint, snapshot)
}

fn profiles_body() -> String {
    format!(
        "<tr2:GetProfiles xmlns:tr2=\"{MEDIA2_NAMESPACE}\"><tr2:Type>All</tr2:Type></tr2:GetProfiles>"
    )
}

fn media_uri_body(profile_token: &str, snapshot: bool) -> Result<(&'static str, String)> {
    media::validate_profile_token(profile_token)?;
    let token = quick_xml::escape::escape(profile_token);
    if snapshot {
        Ok((
            "GetSnapshotUri",
            format!(
                "<tr2:GetSnapshotUri xmlns:tr2=\"{MEDIA2_NAMESPACE}\"><tr2:ProfileToken>{token}</tr2:ProfileToken></tr2:GetSnapshotUri>"
            ),
        ))
    } else {
        Ok((
            "GetStreamUri",
            format!(
                "<tr2:GetStreamUri xmlns:tr2=\"{MEDIA2_NAMESPACE}\"><tr2:Protocol>RTSP</tr2:Protocol><tr2:ProfileToken>{token}</tr2:ProfileToken></tr2:GetStreamUri>"
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_media2_profiles_with_all_linked_configurations() {
        let profiles = media::parse_profiles(
            r#"<Envelope><Body><GetProfilesResponse><Profiles token="main" fixed="true"><Name>Main stream</Name><Configurations><VideoSource token="video-source-config"><SourceToken>sensor-1</SourceToken></VideoSource><VideoEncoder token="video-encoder"><Encoding>H264</Encoding><Resolution><Width>2560</Width><Height>1440</Height></Resolution><RateControl><FrameRateLimit>29.97</FrameRateLimit></RateControl></VideoEncoder><AudioSource token="microphone"/><AudioEncoder token="audio-encoder"><Encoding>AAC</Encoding></AudioEncoder><AudioOutput token="speaker"/><PTZ token="ptz-config"/></Configurations></Profiles></GetProfilesResponse></Body></Envelope>"#,
            media::MediaVersion::Two,
        )
        .expect("profiles");
        assert_eq!(profiles.len(), 1);
        let profile = &profiles[0];
        assert_eq!(profile.token, "main");
        assert_eq!(profile.video_source_token.as_deref(), Some("sensor-1"));
        assert_eq!(profile.encoding.as_deref(), Some("H264"));
        assert_eq!((profile.width, profile.height), (Some(2560), Some(1440)));
        assert_eq!(profile.frame_rate, Some(30));
        assert_eq!(profile.audio_source_token.as_deref(), Some("microphone"));
        assert_eq!(profile.audio_encoding.as_deref(), Some("AAC"));
        assert_eq!(profile.audio_output_token.as_deref(), Some("speaker"));
        assert_eq!(
            profile.ptz_configuration_token.as_deref(),
            Some("ptz-config")
        );
    }

    #[test]
    fn authors_media2_profile_and_uri_requests() {
        assert!(profiles_body().contains("<tr2:Type>All</tr2:Type>"));
        let (_, stream) = media_uri_body("main<&", false).expect("stream request");
        assert!(stream.contains("<tr2:Protocol>RTSP</tr2:Protocol>"));
        assert!(stream.contains("main&lt;&amp;"));
        let (action, snapshot) = media_uri_body("main", true).expect("snapshot request");
        assert_eq!(action, "GetSnapshotUri");
        assert!(!snapshot.contains("Protocol"));
    }
}

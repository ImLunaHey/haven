use crate::integrations::onvif;
use anyhow::{Context, Result};
use reqwest::Url;

pub(super) struct MediaSelection {
    pub version: onvif::MediaVersion,
    pub profiles: Vec<onvif::MediaProfile>,
    pub profile: onvif::MediaProfile,
    pub snapshot_uri: Option<Url>,
    pub stream_uri: Option<Url>,
}

pub(super) async fn select(
    client: &onvif::ServiceClient,
    endpoints: &onvif::ServiceEndpoints,
    preferred_profile: &str,
) -> Result<MediaSelection> {
    let candidates = [
        (onvif::MediaVersion::One, endpoints.media.as_ref()),
        (onvif::MediaVersion::Two, endpoints.media2.as_ref()),
    ];
    let mut failures = Vec::new();
    for (version, endpoint) in candidates {
        let Some(endpoint) = endpoint else {
            continue;
        };
        match select_from_service(client, version, endpoint, preferred_profile).await {
            Ok(selection) => return Ok(selection),
            Err(error) => failures.push(format!("{}: {error:#}", version_name(version))),
        }
    }
    if failures.is_empty() {
        anyhow::bail!("ONVIF camera does not expose a Media or Media2 service");
    }
    anyhow::bail!(
        "ONVIF camera did not expose usable media through any reported service: {}",
        failures.join("; ")
    )
}

async fn select_from_service(
    client: &onvif::ServiceClient,
    version: onvif::MediaVersion,
    endpoint: &Url,
    preferred_profile: &str,
) -> Result<MediaSelection> {
    let profiles = profiles(client, version, endpoint).await?;
    let profile = select_profile(&profiles, preferred_profile)?.clone();
    let (snapshot_uri, stream_uri) = uris(client, version, endpoint, &profile.token).await;
    anyhow::ensure!(
        snapshot_uri.is_some() || stream_uri.is_some(),
        "service returned no usable snapshot or stream URI"
    );
    Ok(MediaSelection {
        version,
        profiles,
        profile,
        snapshot_uri,
        stream_uri,
    })
}

async fn profiles(
    client: &onvif::ServiceClient,
    version: onvif::MediaVersion,
    endpoint: &Url,
) -> Result<Vec<onvif::MediaProfile>> {
    let profiles = match version {
        onvif::MediaVersion::One => onvif::media1_profiles(client, endpoint).await,
        onvif::MediaVersion::Two => onvif::media2_profiles(client, endpoint).await,
    }
    .context("profile request failed")?;
    anyhow::ensure!(!profiles.is_empty(), "service returned no profiles");
    Ok(profiles)
}

async fn uris(
    client: &onvif::ServiceClient,
    version: onvif::MediaVersion,
    endpoint: &Url,
    profile_token: &str,
) -> (Option<Url>, Option<Url>) {
    tokio::join!(
        async {
            snapshot_uri(client, version, endpoint, profile_token)
                .await
                .ok()
        },
        async {
            stream_uri(client, version, endpoint, profile_token)
                .await
                .ok()
        },
    )
}

async fn snapshot_uri(
    client: &onvif::ServiceClient,
    version: onvif::MediaVersion,
    endpoint: &Url,
    profile_token: &str,
) -> Result<Url> {
    match version {
        onvif::MediaVersion::One => {
            onvif::media1_snapshot_uri(client, endpoint, profile_token).await
        }
        onvif::MediaVersion::Two => {
            onvif::media2_snapshot_uri(client, endpoint, profile_token).await
        }
    }
}

async fn stream_uri(
    client: &onvif::ServiceClient,
    version: onvif::MediaVersion,
    endpoint: &Url,
    profile_token: &str,
) -> Result<Url> {
    match version {
        onvif::MediaVersion::One => onvif::media1_stream_uri(client, endpoint, profile_token).await,
        onvif::MediaVersion::Two => onvif::media2_stream_uri(client, endpoint, profile_token).await,
    }
}

fn select_profile<'a>(
    profiles: &'a [onvif::MediaProfile],
    preferred: &str,
) -> Result<&'a onvif::MediaProfile> {
    if !preferred.trim().is_empty() {
        return profiles
            .iter()
            .find(|profile| profile.token == preferred.trim())
            .context("configured profile was not reported");
    }
    profiles
        .iter()
        .max_by_key(|profile| {
            let h264 = profile
                .encoding
                .as_deref()
                .is_some_and(|encoding| encoding.eq_ignore_ascii_case("h264"));
            let pixels = profile.width.unwrap_or(0) as u64 * profile.height.unwrap_or(0) as u64;
            (h264, pixels)
        })
        .context("service returned no media profiles")
}

fn version_name(version: onvif::MediaVersion) -> &'static str {
    match version {
        onvif::MediaVersion::One => "Media1",
        onvif::MediaVersion::Two => "Media2",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[test]
    fn chooses_h264_high_resolution_unless_a_profile_is_explicit() {
        let profiles = vec![
            profile("jpeg", "JPEG", 3840, 2160),
            profile("main", "H264", 1920, 1080),
            profile("sub", "H264", 640, 360),
        ];
        assert_eq!(
            select_profile(&profiles, "").expect("profile").token,
            "main"
        );
        assert_eq!(
            select_profile(&profiles, "sub").expect("profile").token,
            "sub"
        );
        assert!(select_profile(&profiles, "missing").is_err());
    }

    #[tokio::test]
    async fn falls_back_when_media1_rejects_profiles() {
        let (address, server) = media_server(4, true, false).await;
        let selection = select(&client(address), &endpoints(address), "")
            .await
            .expect("Media2 selection");
        assert_media2_selection(&selection);
        server.await.expect("server");
    }

    #[tokio::test]
    async fn falls_back_when_media1_has_profiles_but_no_usable_uris() {
        let (address, server) = media_server(6, false, true).await;
        let selection = select(&client(address), &endpoints(address), "")
            .await
            .expect("Media2 selection");
        assert_media2_selection(&selection);
        server.await.expect("server");
    }

    fn profile(token: &str, encoding: &str, width: u32, height: u32) -> onvif::MediaProfile {
        onvif::MediaProfile {
            token: token.into(),
            encoding: Some(encoding.into()),
            width: Some(width),
            height: Some(height),
            ..Default::default()
        }
    }

    fn assert_media2_selection(selection: &MediaSelection) {
        assert_eq!(selection.version, onvif::MediaVersion::Two);
        assert_eq!(selection.profile.token, "main");
        assert_eq!(selection.profiles.len(), 1);
        assert_eq!(
            selection.snapshot_uri.as_ref().map(Url::scheme),
            Some("http")
        );
        assert_eq!(selection.stream_uri.as_ref().map(Url::scheme), Some("rtsp"));
    }

    fn client(address: std::net::SocketAddr) -> onvif::ServiceClient {
        let device = Url::parse(&format!("http://{address}/device")).expect("device");
        onvif::ServiceClient::new(&device, None, true, 2).expect("client")
    }

    fn endpoints(address: std::net::SocketAddr) -> onvif::ServiceEndpoints {
        onvif::ServiceEndpoints {
            media: Some(Url::parse(&format!("http://{address}/media1")).expect("media1")),
            media2: Some(Url::parse(&format!("http://{address}/media2")).expect("media2")),
            ..Default::default()
        }
    }

    async fn media_server(
        requests: usize,
        reject_media1_profiles: bool,
        reject_media1_uris: bool,
    ) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("address");
        let base = Arc::new(format!("{address}"));
        let server = tokio::spawn(async move {
            for _ in 0..requests {
                serve_request(&listener, &base, reject_media1_profiles, reject_media1_uris).await;
            }
        });
        (address, server)
    }

    async fn serve_request(
        listener: &TcpListener,
        address: &str,
        reject_media1_profiles: bool,
        reject_media1_uris: bool,
    ) {
        let (mut stream, _) = listener.accept().await.expect("accept");
        let request = read_request(&mut stream).await;
        let media1 = request.starts_with("POST /media1 ");
        let rejected = media1
            && ((reject_media1_profiles && request.contains("GetProfiles"))
                || (reject_media1_uris && !request.contains("GetProfiles")));
        let (status, body) = if rejected {
            ("500 Internal Server Error", String::new())
        } else {
            ("200 OK", response_body(&request, address))
        };
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream
            .write_all(response.as_bytes())
            .await
            .expect("response");
    }

    async fn read_request(stream: &mut tokio::net::TcpStream) -> String {
        let mut request = Vec::new();
        let mut buffer = [0_u8; 4096];
        loop {
            let length = stream.read(&mut buffer).await.expect("read");
            if length == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..length]);
            if request.windows(13).any(|value| value == b"</s:Envelope>") {
                break;
            }
        }
        String::from_utf8(request).expect("UTF-8 request")
    }

    fn response_body(request: &str, address: &str) -> String {
        if request.contains("GetProfiles") {
            r#"<Envelope><Body><GetProfilesResponse><Profiles token="main"><Name>Main</Name><Configurations><VideoEncoder><Encoding>H264</Encoding><Resolution><Width>1920</Width><Height>1080</Height></Resolution></VideoEncoder></Configurations></Profiles></GetProfilesResponse></Body></Envelope>"#.into()
        } else if request.contains("GetSnapshotUri") {
            format!("<Envelope><Body><Uri>http://{address}/snapshot.jpg</Uri></Body></Envelope>")
        } else {
            format!("<Envelope><Body><Uri>rtsp://{address}/stream</Uri></Body></Envelope>")
        }
    }
}

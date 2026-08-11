use anyhow::Result;
use reqwest::{
    Url,
    header::{HeaderName, HeaderValue},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct GenericCameraConfig {
    pub enabled: bool,
    pub poll_seconds: u64,
    pub ffmpeg_path: String,
    pub cameras: Vec<GenericCameraTargetConfig>,
}

impl Default for GenericCameraConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            poll_seconds: 30,
            ffmpeg_path: "ffmpeg".into(),
            cameras: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct GenericCameraTargetConfig {
    pub id: String,
    pub name: String,
    pub snapshot_url: String,
    pub stream_url: String,
    pub rtsp_url: String,
    pub username: String,
    pub password: String,
    pub bearer_token: String,
    pub digest_auth: bool,
    pub headers: HashMap<String, String>,
    pub verify_tls: bool,
    pub width: u32,
    pub height: u32,
    pub fps: u16,
}

impl Default for GenericCameraTargetConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            snapshot_url: String::new(),
            stream_url: String::new(),
            rtsp_url: String::new(),
            username: String::new(),
            password: String::new(),
            bearer_token: String::new(),
            digest_auth: false,
            headers: HashMap::new(),
            verify_tls: true,
            width: 1280,
            height: 720,
            fps: 1,
        }
    }
}

pub(super) fn validate(config: &GenericCameraConfig, path: &Path) -> Result<()> {
    anyhow::ensure!(
        (5..=3_600).contains(&config.poll_seconds),
        "{}: generic_camera poll_seconds must be between 5 and 3600",
        path.display()
    );
    anyhow::ensure!(
        !config.ffmpeg_path.trim().is_empty()
            && config.ffmpeg_path.len() <= 4_096
            && !config.ffmpeg_path.contains('\0'),
        "{}: generic_camera ffmpeg_path must be a valid executable path",
        path.display()
    );
    let mut ids = HashSet::new();
    for camera in &config.cameras {
        let id_valid = !camera.id.is_empty()
            && camera.id.len() <= 80
            && camera.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            });
        anyhow::ensure!(
            id_valid
                && ids.insert(camera.id.to_ascii_lowercase())
                && !camera.name.trim().is_empty()
                && camera.name.len() <= 100
                && (!camera.snapshot_url.is_empty()
                    || !camera.stream_url.is_empty()
                    || !camera.rtsp_url.is_empty())
                && [&camera.snapshot_url, &camera.stream_url]
                    .iter()
                    .all(|value| {
                        value.is_empty()
                            || Url::parse(value)
                                .is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
                    })
                && (camera.rtsp_url.is_empty()
                    || Url::parse(&camera.rtsp_url)
                        .is_ok_and(|url| matches!(url.scheme(), "rtsp" | "rtsps")))
                && camera.username.is_empty() == camera.password.is_empty()
                && (camera.bearer_token.is_empty() || camera.username.is_empty())
                && (!camera.digest_auth || !camera.username.is_empty())
                && (160..=7680).contains(&camera.width)
                && (90..=4320).contains(&camera.height)
                && (1..=60).contains(&camera.fps)
                && camera.headers.len() <= 32
                && camera.headers.iter().all(|(name, value)| {
                    name.len() <= 100
                        && value.len() <= 4096
                        && HeaderName::from_bytes(name.as_bytes()).is_ok()
                        && HeaderValue::from_str(value).is_ok()
                }),
            "{}: generic cameras require a unique safe id, name, at least one HTTP(S) snapshot, MJPEG or RTSP URL, one authentication method, valid dimensions and safe headers",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn accepts_valid_http_camera() {
        let config: Config = toml::from_str(
            r#"[generic_camera]
enabled = true

[[generic_camera.cameras]]
id = "front-door"
name = "Front Door"
snapshot_url = "https://camera.local/snapshot.jpg"
stream_url = "https://camera.local/live.mjpg"
rtsp_url = ""
bearer_token = "secret"
digest_auth = false
width = 1920
height = 1080
fps = 15"#,
        )
        .expect("valid camera config");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn rejects_conflicting_authentication_methods() {
        let config: Config = toml::from_str(
            r#"[[generic_camera.cameras]]
id = "front-door"
name = "Front Door"
snapshot_url = "https://camera.local/snapshot.jpg"
username = "camera"
password = "secret"
bearer_token = "also-secret""#,
        )
        .expect("valid TOML shape");
        assert!(config.validate(Path::new("test.toml")).is_err());
    }

    #[test]
    fn accepts_stream_only_camera() {
        let config: Config = toml::from_str(
            r#"[[generic_camera.cameras]]
id = "garage"
name = "Garage"
stream_url = "http://camera.local/live.mjpg""#,
        )
        .expect("valid TOML shape");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn accepts_rtsp_only_camera() {
        let config: Config = toml::from_str(
            r#"[[generic_camera.cameras]]
id = "driveway"
name = "Driveway"
rtsp_url = "rtsps://camera.local/live""#,
        )
        .expect("valid TOML shape");
        assert!(config.validate(Path::new("test.toml")).is_ok());
    }

    #[test]
    fn digest_auth_requires_username_and_password() {
        let config: Config = toml::from_str(
            r#"[[generic_camera.cameras]]
id = "garage"
name = "Garage"
snapshot_url = "http://camera.local/snapshot.jpg"
digest_auth = true"#,
        )
        .expect("valid TOML shape");
        assert!(config.validate(Path::new("test.toml")).is_err());
    }
}

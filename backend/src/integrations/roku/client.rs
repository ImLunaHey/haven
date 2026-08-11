use anyhow::{Context, Result};
use futures::StreamExt;

use super::{RokuDevice, RokuSnapshot, codec};

const MAX_XML_BYTES: usize = 512 * 1024;

pub(super) fn client(timeout_seconds: u64) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_seconds))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .context("could not build Roku HTTP client")
}

pub(super) async fn observe(client: &reqwest::Client, device: &RokuDevice) -> Result<RokuSnapshot> {
    let (info, apps, active, player) = tokio::join!(
        get(client, device, "query/device-info"),
        get(client, device, "query/apps"),
        get(client, device, "query/active-app"),
        get(client, device, "query/media-player"),
    );
    codec::parse(&info?, &apps?, &active?, player.ok().as_deref())
}

pub(super) async fn post(client: &reqwest::Client, device: &RokuDevice, path: &str) -> Result<()> {
    let response = client.post(url(device, path)?).send().await?;
    anyhow::ensure!(
        response.status().is_success(),
        "Roku HTTP status {}",
        response.status()
    );
    Ok(())
}

async fn get(client: &reqwest::Client, device: &RokuDevice, path: &str) -> Result<String> {
    let response = client.get(url(device, path)?).send().await?;
    anyhow::ensure!(
        response.status().is_success(),
        "Roku HTTP status {}",
        response.status()
    );
    anyhow::ensure!(
        response
            .content_length()
            .is_none_or(|size| size <= MAX_XML_BYTES as u64),
        "Roku response is too large"
    );
    let mut bytes = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        anyhow::ensure!(
            bytes.len() + chunk.len() <= MAX_XML_BYTES,
            "Roku response is too large"
        );
        bytes.extend_from_slice(&chunk);
    }
    String::from_utf8(bytes).context("Roku response is not UTF-8")
}

fn url(device: &RokuDevice, path: &str) -> Result<reqwest::Url> {
    let mut url = reqwest::Url::parse(&device.base_url)?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| anyhow::anyhow!("invalid Roku base URL"))?;
        segments.pop_if_empty();
        for segment in path.split('/') {
            anyhow::ensure!(
                !segment.is_empty() && segment.len() <= 256,
                "invalid Roku path"
            );
            segments.push(segment);
        }
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_paths_are_encoded_as_path_segments() {
        let device = RokuDevice {
            id: "roku".into(),
            base_url: "http://10.0.0.8:8060".into(),
        };
        assert_eq!(
            url(&device, "keypress/Home").expect("url").as_str(),
            "http://10.0.0.8:8060/keypress/Home"
        );
        assert_eq!(
            url(&device, "launch/app id").expect("url").as_str(),
            "http://10.0.0.8:8060/launch/app%20id"
        );
    }
}

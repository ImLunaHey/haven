use anyhow::{Context, Result};
use futures::StreamExt;

const MAX_BODY_BYTES: usize = 1024 * 1024;

pub(super) fn client(timeout_seconds: u64) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_seconds))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .context("could not build UPnP HTTP client")
}

pub(super) async fn bounded_body(response: reqwest::Response) -> Result<Vec<u8>> {
    anyhow::ensure!(
        response.status().is_success(),
        "UPnP HTTP status {}",
        response.status()
    );
    anyhow::ensure!(
        response
            .content_length()
            .is_none_or(|length| length <= MAX_BODY_BYTES as u64),
        "UPnP response is too large"
    );
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("could not read UPnP response")?;
        anyhow::ensure!(
            body.len() + chunk.len() <= MAX_BODY_BYTES,
            "UPnP response is too large"
        );
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_limit_is_deliberately_small() {
        assert_eq!(MAX_BODY_BYTES, 1024 * 1024);
    }
}

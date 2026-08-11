use super::{IppPrinter, codec};
use anyhow::{Context, Result};
use futures::StreamExt;
use reqwest::{Client, redirect::Policy};
use std::time::Duration;

const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;

pub async fn get_printer_attributes(
    config: &crate::config::IppConfig,
    printer: &IppPrinter,
) -> Result<codec::IppAttributes> {
    let client = Client::builder()
        .timeout(Duration::from_secs(config.timeout_seconds))
        .redirect(Policy::none())
        .danger_accept_invalid_certs(!config.verify_tls)
        .build()
        .context("could not build IPP client")?;
    let endpoint = format!(
        "{}://{}:{}/{}",
        if printer.secure { "https" } else { "http" },
        host(&printer.host),
        printer.port,
        printer.resource
    );
    let printer_uri = format!(
        "ipp{}://{}:{}/{}",
        if printer.secure { "s" } else { "" },
        host(&printer.host),
        printer.port,
        printer.resource
    );
    let response = client
        .post(endpoint)
        .header("content-type", "application/ipp")
        .header("accept", "application/ipp")
        .body(codec::request(&printer_uri))
        .send()
        .await
        .context("IPP request failed")?
        .error_for_status()
        .context("printer rejected IPP request")?;
    let mut stream = response.bytes_stream();
    let mut body = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("could not read IPP response")?;
        anyhow::ensure!(
            body.len().saturating_add(chunk.len()) <= MAX_RESPONSE_BYTES,
            "IPP response exceeded the size limit"
        );
        body.extend_from_slice(&chunk);
    }
    codec::parse(&body)
}

fn host(address: &std::net::IpAddr) -> String {
    match address {
        std::net::IpAddr::V4(address) => address.to_string(),
        std::net::IpAddr::V6(address) => format!("[{address}]"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_printer_urls_are_bracketed() {
        assert_eq!(host(&"10.0.0.20".parse().expect("IPv4")), "10.0.0.20");
        assert_eq!(host(&"fd00::20".parse().expect("IPv6")), "[fd00::20]");
    }
}

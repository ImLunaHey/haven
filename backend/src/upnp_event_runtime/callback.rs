use anyhow::{Context, Result};
use std::net::{IpAddr, SocketAddr};
use tokio::net::UdpSocket;

pub(super) async fn callback_url(
    event_url: &reqwest::Url,
    server_bind: &str,
    token: &str,
) -> Result<reqwest::Url> {
    let host = event_url
        .host_str()
        .and_then(|host| host.parse::<IpAddr>().ok())
        .context("UPnP event host is not an IP address")?;
    let endpoint = SocketAddr::new(
        host,
        event_url
            .port_or_known_default()
            .context("UPnP event URL has no port")?,
    );
    let bind = if endpoint.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = UdpSocket::bind(bind)
        .await
        .context("could not select UPnP callback route")?;
    socket
        .connect(endpoint)
        .await
        .context("could not select UPnP callback address")?;
    let local_ip = socket.local_addr()?.ip();
    let callback_port = server_bind
        .parse::<SocketAddr>()
        .context("server bind must be a socket address for UPnP eventing")?
        .port();
    let host = match local_ip {
        IpAddr::V4(address) => address.to_string(),
        IpAddr::V6(address) => format!("[{address}]"),
    };
    reqwest::Url::parse(&format!(
        "http://{host}:{callback_port}/api/integrations/upnp/events/{token}"
    ))
    .context("could not build UPnP callback URL")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn callback_uses_the_route_to_the_device_and_public_server_port() {
        let url = callback_url(
            &reqwest::Url::parse("http://127.0.0.1:1400/events").expect("event URL"),
            "0.0.0.0:8080",
            "secret",
        )
        .await
        .expect("callback URL");
        assert_eq!(
            url.as_str(),
            "http://127.0.0.1:8080/api/integrations/upnp/events/secret"
        );
    }
}

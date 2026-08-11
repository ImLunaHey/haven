use anyhow::{Context, Result};
use quick_xml::{Reader, events::Event};
use reqwest::{Method, Url};
use std::time::Duration;

const MIN_LEASE_SECONDS: u64 = 30;
const MAX_LEASE_SECONDS: u64 = 86_400;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventLease {
    pub sid: String,
    pub renew_after: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventNotification {
    pub sid: String,
    pub sequence: u32,
}

pub async fn subscribe(
    client: &reqwest::Client,
    event_url: &Url,
    callback_url: &Url,
    requested_seconds: u64,
) -> Result<EventLease> {
    anyhow::ensure!(
        callback_url.scheme() == "http",
        "GENA callback must use HTTP"
    );
    let response = client
        .request(custom_method(b"SUBSCRIBE")?, event_url.clone())
        .header("CALLBACK", format!("<{callback_url}>"))
        .header("NT", "upnp:event")
        .header("TIMEOUT", timeout_header(requested_seconds))
        .send()
        .await
        .context("UPnP event subscription failed")?;
    response_lease(response, event_url, None, requested_seconds)
}

pub async fn renew(
    client: &reqwest::Client,
    event_url: &Url,
    sid: &str,
    requested_seconds: u64,
) -> Result<EventLease> {
    let response = client
        .request(custom_method(b"SUBSCRIBE")?, event_url.clone())
        .header("SID", sid)
        .header("TIMEOUT", timeout_header(requested_seconds))
        .send()
        .await
        .context("UPnP event subscription renewal failed")?;
    response_lease(response, event_url, Some(sid), requested_seconds)
}

pub async fn unsubscribe(client: &reqwest::Client, event_url: &Url, sid: &str) -> Result<()> {
    let response = client
        .request(custom_method(b"UNSUBSCRIBE")?, event_url.clone())
        .header("SID", sid)
        .send()
        .await
        .context("UPnP event unsubscription failed")?;
    anyhow::ensure!(
        response.status().is_success(),
        "UPnP event unsubscription returned {}",
        response.status()
    );
    ensure_same_host(response.url(), event_url)
}

pub fn validate_notification(
    nt: Option<&str>,
    nts: Option<&str>,
    sid: Option<&str>,
    sequence: Option<&str>,
    body: &[u8],
) -> Result<EventNotification> {
    anyhow::ensure!(
        nt.is_some_and(|value| value.eq_ignore_ascii_case("upnp:event")),
        "invalid UPnP event type"
    );
    anyhow::ensure!(
        nts.is_some_and(|value| value.eq_ignore_ascii_case("upnp:propchange")),
        "invalid UPnP event subtype"
    );
    let sid = sid
        .map(str::trim)
        .filter(|value| value.starts_with("uuid:") && value.len() <= 256)
        .context("invalid UPnP subscription id")?
        .to_owned();
    let sequence = sequence
        .context("missing UPnP event sequence")?
        .trim()
        .parse::<u32>()
        .context("invalid UPnP event sequence")?;
    validate_property_set(body)?;
    Ok(EventNotification { sid, sequence })
}

fn response_lease(
    response: reqwest::Response,
    requested_url: &Url,
    current_sid: Option<&str>,
    requested_seconds: u64,
) -> Result<EventLease> {
    anyhow::ensure!(
        response.status().is_success(),
        "UPnP event subscription returned {}",
        response.status()
    );
    ensure_same_host(response.url(), requested_url)?;
    let sid = response
        .headers()
        .get("sid")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| value.starts_with("uuid:") && value.len() <= 256)
        .or(current_sid)
        .context("UPnP subscription response has no valid SID")?
        .to_owned();
    let granted = response
        .headers()
        .get("timeout")
        .and_then(|value| value.to_str().ok())
        .and_then(parse_timeout)
        .unwrap_or(requested_seconds)
        .clamp(MIN_LEASE_SECONDS, MAX_LEASE_SECONDS);
    Ok(EventLease {
        sid,
        renew_after: Duration::from_secs((granted / 2).max(15)),
    })
}

fn ensure_same_host(actual: &Url, requested: &Url) -> Result<()> {
    anyhow::ensure!(
        actual.scheme() == requested.scheme()
            && actual.host_str() == requested.host_str()
            && actual.port_or_known_default() == requested.port_or_known_default(),
        "UPnP event request redirected to another origin"
    );
    Ok(())
}

fn custom_method(value: &[u8]) -> Result<Method> {
    Method::from_bytes(value).context("invalid UPnP event method")
}

fn timeout_header(seconds: u64) -> String {
    format!(
        "Second-{}",
        seconds.clamp(MIN_LEASE_SECONDS, MAX_LEASE_SECONDS)
    )
}

fn parse_timeout(value: &str) -> Option<u64> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("infinite") {
        return Some(MAX_LEASE_SECONDS);
    }
    value
        .strip_prefix("Second-")
        .or_else(|| value.strip_prefix("second-"))?
        .parse()
        .ok()
}

fn validate_property_set(body: &[u8]) -> Result<()> {
    let mut reader = Reader::from_reader(body);
    reader.config_mut().trim_text(true);
    let mut property_set = false;
    let mut property = false;
    loop {
        match reader.read_event().context("invalid UPnP event XML")? {
            Event::Start(element) | Event::Empty(element) => {
                let name = element.local_name();
                if name.as_ref().eq_ignore_ascii_case(b"propertyset") {
                    property_set = true;
                } else if name.as_ref().eq_ignore_ascii_case(b"property") {
                    property = true;
                }
            }
            Event::DocType(_) => anyhow::bail!("UPnP event XML cannot contain a document type"),
            Event::Eof => break,
            _ => {}
        }
    }
    anyhow::ensure!(property_set && property, "UPnP event has no property set");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn validates_standard_property_changes_and_rejects_spoofed_headers() {
        let body = br#"<e:propertyset xmlns:e="urn:schemas-upnp-org:event-1-0"><e:property><LastChange>&lt;Event /&gt;</LastChange></e:property></e:propertyset>"#;
        let event = validate_notification(
            Some("upnp:event"),
            Some("upnp:propchange"),
            Some("uuid:subscription-1"),
            Some("42"),
            body,
        )
        .expect("notification");
        assert_eq!(event.sequence, 42);
        assert!(validate_notification(None, None, None, None, body).is_err());
        assert!(
            validate_notification(
                Some("upnp:event"),
                Some("upnp:propchange"),
                Some("uuid:subscription-1"),
                Some("42"),
                b"<not-an-event />",
            )
            .is_err()
        );
    }

    #[test]
    fn lease_headers_are_bounded_and_tolerate_legacy_infinite_responses() {
        assert_eq!(timeout_header(1), "Second-30");
        assert_eq!(parse_timeout("Second-1800"), Some(1800));
        assert_eq!(parse_timeout("infinite"), Some(MAX_LEASE_SECONDS));
    }

    #[tokio::test]
    async fn sends_a_standard_gena_subscription() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let endpoint = listener.local_addr().expect("endpoint");
        let exchange = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = Vec::new();
            let mut buffer = [0_u8; 2048];
            while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                let size = stream.read(&mut buffer).await.expect("read");
                if size == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..size]);
            }
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nSID: uuid:lease-1\r\nTIMEOUT: Second-120\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .await
                .expect("response");
            String::from_utf8(request).expect("request")
        });
        let event_url = Url::parse(&format!("http://{endpoint}/events")).expect("event URL");
        let callback_url = Url::parse("http://127.0.0.1:8080/api/integrations/upnp/events/token")
            .expect("callback URL");
        let lease = subscribe(&reqwest::Client::new(), &event_url, &callback_url, 300)
            .await
            .expect("subscription");
        assert_eq!(lease.sid, "uuid:lease-1");
        assert_eq!(lease.renew_after, Duration::from_secs(60));
        let request = exchange.await.expect("exchange");
        assert!(request.starts_with("SUBSCRIBE /events HTTP/1.1"));
        assert!(
            request
                .contains("callback: <http://127.0.0.1:8080/api/integrations/upnp/events/token>")
        );
        assert!(request.contains("nt: upnp:event"));
    }
}

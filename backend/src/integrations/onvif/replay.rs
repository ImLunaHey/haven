use super::{ServiceClient, xml};
use anyhow::{Context, Result};
use reqwest::Url;

const REPLAY_NAMESPACE: &str = "http://www.onvif.org/ver10/replay/wsdl";

pub async fn uri(client: &ServiceClient, endpoint: &Url, recording_token: &str) -> Result<Url> {
    validate_token(recording_token)?;
    let token = quick_xml::escape::escape(recording_token);
    let response = client
        .action(
            endpoint,
            &format!("{REPLAY_NAMESPACE}/GetReplayUri"),
            &format!("<trp:GetReplayUri xmlns:trp=\"{REPLAY_NAMESPACE}\"><trp:StreamSetup><tt:Stream xmlns:tt=\"http://www.onvif.org/ver10/schema\">RTP-Unicast</tt:Stream><tt:Transport xmlns:tt=\"http://www.onvif.org/ver10/schema\"><tt:Protocol>RTSP</tt:Protocol></tt:Transport></trp:StreamSetup><trp:RecordingToken>{token}</trp:RecordingToken></trp:GetReplayUri>"),
        )
        .await?;
    parse_uri(&response, endpoint)
}

fn parse_uri(response: &str, endpoint: &Url) -> Result<Url> {
    let values = xml::elements(response, 2 * 1024 * 1024)?;
    let value = xml::first_text(&values, "Uri").context("replay response has no URI")?;
    let uri = Url::parse(value).context("replay response returned an invalid URI")?;
    anyhow::ensure!(
        matches!(uri.scheme(), "rtsp" | "rtsps"),
        "replay URI is not RTSP(S)"
    );
    anyhow::ensure!(
        uri.host_str() == endpoint.host_str(),
        "replay URI escaped the camera host"
    );
    Ok(uri)
}

fn validate_token(token: &str) -> Result<()> {
    anyhow::ensure!(
        !token.is_empty() && token.len() <= 256 && !token.contains(['\0', '\r', '\n']),
        "invalid recording token"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn requests_unicast_rtsp_replay_and_escapes_the_internal_token() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = vec![0_u8; 8_192];
            let length = stream.read(&mut request).await.expect("request");
            let request = String::from_utf8_lossy(&request[..length]);
            assert!(request.contains("RTP-Unicast"));
            assert!(request.contains("<tt:Protocol>RTSP</tt:Protocol>"));
            assert!(request.contains("recording&lt;&amp;"));
            let body = format!(
                "<GetReplayUriResponse><Uri>rtsp://{address}/archive</Uri></GetReplayUriResponse>"
            );
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream
                .write_all(response.as_bytes())
                .await
                .expect("response");
        });
        let endpoint = Url::parse(&format!("http://{address}/replay")).expect("endpoint");
        let client = ServiceClient::new(&endpoint, None, true, 2).expect("client");
        let replay = uri(&client, &endpoint, "recording<&")
            .await
            .expect("replay URI");
        assert_eq!(replay.scheme(), "rtsp");
        server.await.expect("server");
    }

    #[test]
    fn rejects_cross_origin_or_non_rtsp_replay_uris() {
        let endpoint = Url::parse("http://10.0.0.20/onvif/replay").expect("endpoint");
        assert!(parse_uri("<Uri>rtsp://10.0.0.99/archive</Uri>", &endpoint).is_err());
        assert!(parse_uri("<Uri>https://10.0.0.20/archive</Uri>", &endpoint).is_err());
    }
}

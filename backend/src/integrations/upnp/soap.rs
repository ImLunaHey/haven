use super::{Service, http};
use anyhow::{Context, Result};
use quick_xml::{Reader, events::Event};
use std::collections::HashMap;

pub(super) async fn action(
    client: &reqwest::Client,
    service: &Service,
    action: &str,
    arguments: &[(&str, &str)],
) -> Result<HashMap<String, String>> {
    let body = envelope(&service.service_type, action, arguments);
    let response = client
        .post(service.control_url.clone())
        .header("Content-Type", "text/xml; charset=\"utf-8\"")
        .header(
            "SOAPAction",
            format!("\"{}#{}\"", service.service_type, action),
        )
        .body(body)
        .send()
        .await
        .context("UPnP SOAP request failed")?;
    let body = http::bounded_body(response).await?;
    parse_values(&body)
}

fn envelope(service_type: &str, action: &str, arguments: &[(&str, &str)]) -> String {
    let arguments = arguments
        .iter()
        .map(|(name, value)| format!("<{name}>{}</{name}>", escape(value)))
        .collect::<String>();
    format!(
        "<?xml version=\"1.0\"?><s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{action} xmlns:u=\"{service_type}\">{arguments}</u:{action}></s:Body></s:Envelope>"
    )
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn parse_values(body: &[u8]) -> Result<HashMap<String, String>> {
    let mut reader = Reader::from_reader(body);
    reader.config_mut().trim_text(true);
    let mut values = HashMap::new();
    let mut field = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                field = Some(String::from_utf8_lossy(start.local_name().as_ref()).into_owned());
            }
            Ok(Event::Text(text)) => {
                if let Some(name) = field.take() {
                    let decoded = text.decode()?;
                    values.insert(name, quick_xml::escape::unescape(&decoded)?.into_owned());
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid UPnP SOAP response"),
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_action_arguments() {
        let body = envelope("urn:test", "SetName", &[("NewName", "A&B <room>")]);
        assert!(body.contains("<NewName>A&amp;B &lt;room&gt;</NewName>"));
    }

    #[test]
    fn parses_namespaced_soap_values() {
        let values = parse_values(br#"<s:Envelope xmlns:s="urn:soap"><s:Body><u:GetStatusInfoResponse xmlns:u="urn:service"><NewConnectionStatus>Connected</NewConnectionStatus><NewUptime>42</NewUptime></u:GetStatusInfoResponse></s:Body></s:Envelope>"#).expect("response");
        assert_eq!(
            values.get("NewConnectionStatus").map(String::as_str),
            Some("Connected")
        );
        assert_eq!(values.get("NewUptime").map(String::as_str), Some("42"));
    }
}

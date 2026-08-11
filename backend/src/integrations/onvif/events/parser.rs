use super::{OnvifEvent, PullPointSubscription};
use crate::integrations::onvif::{ServiceClient, xml};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use quick_xml::{
    Reader,
    encoding::Decoder,
    events::{BytesStart, Event},
};
use std::collections::HashMap;

pub(super) fn subscription(client: &ServiceClient, payload: &str) -> Result<PullPointSubscription> {
    let elements = xml::elements(payload, 2 * 1024 * 1024)?;
    let address = elements
        .iter()
        .find(|element| {
            element.path.last().is_some_and(|name| name == "Address")
                && element
                    .path
                    .iter()
                    .any(|name| name == "SubscriptionReference")
        })
        .map(|element| element.text.as_str())
        .context("ONVIF event subscription has no endpoint")?;
    let endpoint = client.endpoint(address)?;
    let termination_time = xml::first_text(&elements, "TerminationTime")
        .map(DateTime::parse_from_rfc3339)
        .transpose()
        .context("ONVIF event subscription has an invalid termination time")?
        .map(|value| value.with_timezone(&Utc));
    Ok(PullPointSubscription {
        endpoint,
        termination_time,
    })
}

pub(super) fn notifications(payload: &str) -> Result<Vec<OnvifEvent>> {
    anyhow::ensure!(
        payload.len() <= 2 * 1024 * 1024,
        "ONVIF event response is too large"
    );
    let mut reader = Reader::from_str(payload);
    reader.config_mut().trim_text(false);
    let mut events = Vec::new();
    let mut current = None::<OnvifEvent>;
    let mut path = Vec::<String>::new();
    let mut section = Section::None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                let name = local_name(&start);
                if name == "NotificationMessage" {
                    current = Some(OnvifEvent::default());
                } else if name == "Message" {
                    set_message_metadata(&mut current, &start, reader.decoder())?;
                }
                section = section.enter(&name);
                path.push(name);
            }
            Ok(Event::Empty(start)) => {
                let name = local_name(&start);
                if name == "SimpleItem" {
                    insert_simple_item(&mut current, section, &start, reader.decoder())?;
                } else if name == "Message" {
                    set_message_metadata(&mut current, &start, reader.decoder())?;
                }
            }
            Ok(Event::Text(text)) if path.last().is_some_and(|name| name == "Topic") => {
                if let Some(event) = current.as_mut() {
                    event.topic.push_str(&text.decode()?);
                }
            }
            Ok(Event::CData(text)) if path.last().is_some_and(|name| name == "Topic") => {
                if let Some(event) = current.as_mut() {
                    event.topic.push_str(&text.decode()?);
                }
            }
            Ok(Event::GeneralRef(reference)) if path.last().is_some_and(|name| name == "Topic") => {
                if let Some(event) = current.as_mut() {
                    event.topic.push_str(&xml::reference_text(&reference)?);
                }
            }
            Ok(Event::End(end)) => {
                let name = String::from_utf8_lossy(end.local_name().as_ref()).into_owned();
                if name == "NotificationMessage" {
                    if let Some(mut event) = current.take() {
                        event.topic = event.topic.trim().to_owned();
                        if !event.topic.is_empty() {
                            events.push(event);
                            if events.len() == 128 {
                                break;
                            }
                        }
                    }
                    section = Section::None;
                } else {
                    section = section.leave(&name);
                }
                path.pop();
            }
            Ok(Event::DocType(_)) => anyhow::bail!("ONVIF event XML cannot contain a doctype"),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid ONVIF event XML"),
        }
    }
    anyhow::ensure!(current.is_none(), "ONVIF event XML is incomplete");
    Ok(events)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    None,
    Source,
    Data,
}

impl Section {
    fn enter(self, name: &str) -> Self {
        match name {
            "Source" => Self::Source,
            "Data" => Self::Data,
            _ => self,
        }
    }

    fn leave(self, name: &str) -> Self {
        match name {
            "Source" if self == Self::Source => Self::None,
            "Data" if self == Self::Data => Self::None,
            _ => self,
        }
    }
}

fn set_message_metadata(
    current: &mut Option<OnvifEvent>,
    start: &BytesStart<'_>,
    decoder: Decoder,
) -> Result<()> {
    let Some(event) = current.as_mut() else {
        return Ok(());
    };
    let attributes = attributes(start, decoder)?;
    event.timestamp = attributes
        .get("UtcTime")
        .map(|value| DateTime::parse_from_rfc3339(value))
        .transpose()
        .context("ONVIF event has an invalid UTC time")?
        .map(|value| value.with_timezone(&Utc));
    event.property_operation = attributes.get("PropertyOperation").cloned();
    Ok(())
}

fn insert_simple_item(
    current: &mut Option<OnvifEvent>,
    section: Section,
    start: &BytesStart<'_>,
    decoder: Decoder,
) -> Result<()> {
    let Some(event) = current.as_mut() else {
        return Ok(());
    };
    let attributes = attributes(start, decoder)?;
    let (Some(name), Some(value)) = (attributes.get("Name"), attributes.get("Value")) else {
        return Ok(());
    };
    anyhow::ensure!(
        !name.is_empty() && name.len() <= 256 && value.len() <= 4096,
        "ONVIF event item exceeds its bounds"
    );
    let target = match section {
        Section::Source => &mut event.source,
        Section::Data => &mut event.data,
        Section::None => return Ok(()),
    };
    anyhow::ensure!(target.len() < 64, "ONVIF event has too many items");
    target.insert(name.clone(), value.clone());
    Ok(())
}

fn attributes(start: &BytesStart<'_>, decoder: Decoder) -> Result<HashMap<String, String>> {
    start
        .attributes()
        .with_checks(false)
        .map(|attribute| {
            let attribute = attribute?;
            Ok((
                String::from_utf8_lossy(attribute.key.local_name().as_ref()).into_owned(),
                attribute.decode_and_unescape_value(decoder)?.into_owned(),
            ))
        })
        .collect()
}

fn local_name(start: &BytesStart<'_>) -> String {
    String::from_utf8_lossy(start.local_name().as_ref()).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Url;

    #[test]
    fn accepts_only_origin_locked_pull_point_endpoints() {
        let client = ServiceClient::new(
            &Url::parse("http://10.0.0.20/onvif/device_service").expect("URL"),
            None,
            true,
            2,
        )
        .expect("client");
        let parsed = subscription(&client, r#"<Envelope><Body><CreatePullPointSubscriptionResponse><SubscriptionReference><Address>http://10.0.0.20/onvif/events/subscription/1</Address></SubscriptionReference><TerminationTime>2026-08-11T12:00:00Z</TerminationTime></CreatePullPointSubscriptionResponse></Body></Envelope>"#).expect("subscription");
        assert_eq!(parsed.endpoint.path(), "/onvif/events/subscription/1");
        assert!(parsed.termination_time.is_some());
        assert!(subscription(&client, "<SubscriptionReference><Address>http://10.0.0.99/private</Address></SubscriptionReference>").is_err());
    }

    #[test]
    fn parses_motion_and_digital_input_notifications() {
        let events = notifications(r#"<Envelope><Body><PullMessagesResponse><NotificationMessage><Topic>tns1:RuleEngine/CellMotionDetector/Motion</Topic><Message><Message UtcTime="2026-08-11T10:20:30Z" PropertyOperation="Changed"><Source><SimpleItem Name="VideoSourceConfigurationToken" Value="source-1" /></Source><Data><SimpleItem Name="IsMotion" Value="true" /></Data></Message></Message></NotificationMessage><NotificationMessage><Topic>tns1:Device/Trigger/DigitalInput</Topic><Message><Message UtcTime="2026-08-11T10:21:00Z"><Source><SimpleItem Name="InputToken" Value="door" /></Source><Data><SimpleItem Name="LogicalState" Value="inactive" /></Data></Message></Message></NotificationMessage></PullMessagesResponse></Body></Envelope>"#).expect("events");
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].active(), Some(true));
        assert_eq!(
            events[0]
                .source
                .get("VideoSourceConfigurationToken")
                .map(String::as_str),
            Some("source-1")
        );
        assert_eq!(events[1].active(), Some(false));
    }
}

use crate::integrations::upnp;
use anyhow::{Context, Result};
use quick_xml::{Reader, events::Event};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SonosAlarm {
    pub id: u32,
    pub start_time: String,
    pub duration: String,
    pub recurrence: String,
    pub enabled: bool,
    pub room_uid: String,
    pub program_uri: String,
    pub play_mode: String,
    pub volume: u8,
    pub include_linked_zones: bool,
}

pub async fn list_alarms(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
) -> Result<Vec<SonosAlarm>> {
    let service = device
        .service("AlarmClock")
        .ok_or_else(|| anyhow::anyhow!("Sonos player has no AlarmClock service"))?;
    let values = upnp::soap_action(client, service, "ListAlarms", &[]).await?;
    parse(
        values
            .get("CurrentAlarmList")
            .map(String::as_str)
            .unwrap_or_default(),
    )
}

fn parse(xml: &str) -> Result<Vec<SonosAlarm>> {
    anyhow::ensure!(xml.len() <= 512 * 1024, "Sonos alarm list is too large");
    let mut reader = Reader::from_str(xml);
    let mut alarms = Vec::new();
    let mut ids = HashSet::new();
    loop {
        match reader.read_event().context("invalid Sonos alarm XML")? {
            Event::Start(start) | Event::Empty(start)
                if start.local_name().as_ref() == b"Alarm" =>
            {
                let alarm = alarm(&reader, &start)?;
                anyhow::ensure!(ids.insert(alarm.id), "duplicate Sonos alarm");
                alarms.push(alarm);
                anyhow::ensure!(alarms.len() <= 256, "too many Sonos alarms");
            }
            Event::DocType(_) => anyhow::bail!("Sonos alarms cannot contain a document type"),
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(alarms)
}

fn alarm(reader: &Reader<&[u8]>, start: &quick_xml::events::BytesStart<'_>) -> Result<SonosAlarm> {
    let attribute = |name: &[u8], maximum| -> Result<String> {
        let value = start
            .attributes()
            .with_checks(false)
            .find_map(|attribute| match attribute {
                Ok(attribute) if attribute.key.local_name().as_ref() == name => Some(
                    attribute
                        .decode_and_unescape_value(reader.decoder())
                        .map(|value| value.into_owned())
                        .context("invalid Sonos alarm attribute value"),
                ),
                Ok(_) => None,
                Err(error) => Some(Err(
                    anyhow::Error::new(error).context("invalid Sonos alarm attribute")
                )),
            })
            .transpose()?
            .unwrap_or_default();
        anyhow::ensure!(value.len() <= maximum, "Sonos alarm attribute is too long");
        Ok(value)
    };
    let start_time = attribute(b"StartLocalTime", 16)?;
    let duration = attribute(b"Duration", 16)?;
    anyhow::ensure!(
        valid_time(&start_time) && valid_time(&duration),
        "invalid Sonos alarm time"
    );
    let volume = attribute(b"Volume", 3)?.parse::<u8>()?;
    anyhow::ensure!(volume <= 100, "invalid Sonos alarm volume");
    Ok(SonosAlarm {
        id: attribute(b"ID", 10)?.parse()?,
        start_time,
        duration,
        recurrence: attribute(b"Recurrence", 64)?,
        enabled: boolean(&attribute(b"Enabled", 8)?)
            .context("invalid Sonos alarm enabled state")?,
        room_uid: attribute(b"RoomUUID", 128)?,
        program_uri: attribute(b"ProgramURI", 2048)?,
        play_mode: attribute(b"PlayMode", 32)?,
        volume,
        include_linked_zones: boolean(&attribute(b"IncludeLinkedZones", 8)?)
            .context("invalid Sonos linked-zone alarm state")?,
    })
}

fn boolean(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

fn valid_time(value: &str) -> bool {
    let parts = value
        .split(':')
        .map(str::parse::<u8>)
        .collect::<Result<Vec<_>, _>>();
    parts.is_ok_and(|parts| parts.len() == 3 && parts[0] <= 23 && parts[1] <= 59 && parts[2] <= 59)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_typed_alarm_state() {
        let alarms = parse(r#"<Alarms><Alarm ID="7" StartLocalTime="07:30:00" Duration="00:45:00" Recurrence="WEEKDAYS" Enabled="1" RoomUUID="RINCON_A01400" ProgramURI="x-rincon-buzzer:0" PlayMode="NORMAL" Volume="28" IncludeLinkedZones="0"/></Alarms>"#).expect("alarms");
        assert_eq!(alarms.len(), 1);
        assert!(alarms[0].enabled);
        assert_eq!(alarms[0].volume, 28);
        assert_eq!(alarms[0].recurrence, "WEEKDAYS");
    }

    #[test]
    fn rejects_invalid_alarm_values_and_xml_entities() {
        assert!(parse(r#"<Alarms><Alarm ID="1" StartLocalTime="25:00:00" Duration="00:00:00" Recurrence="DAILY" Enabled="1" RoomUUID="R" ProgramURI="" PlayMode="NORMAL" Volume="20" IncludeLinkedZones="0"/></Alarms>"#).is_err());
        assert!(parse("<!DOCTYPE alarms><Alarms/>").is_err());
    }
}

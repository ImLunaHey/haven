use super::canonical_uid;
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
    pub program_metadata: String,
    pub play_mode: String,
    pub volume: u8,
    pub include_linked_zones: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SonosAlarmSpec {
    pub start_time: String,
    pub duration: String,
    pub recurrence: String,
    pub enabled: bool,
    pub room_uid: String,
    pub program_uri: String,
    pub program_metadata: String,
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

pub async fn save_alarm(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
    id: Option<u32>,
    spec: &SonosAlarmSpec,
) -> Result<u32> {
    validate_spec(spec)?;
    let service = device
        .service("AlarmClock")
        .context("Sonos player has no AlarmClock service")?;
    let mut arguments = Vec::<(&str, String)>::new();
    if let Some(id) = id {
        arguments.push(("ID", id.to_string()));
    }
    arguments.extend([
        ("StartLocalTime", spec.start_time.clone()),
        ("Duration", spec.duration.clone()),
        ("Recurrence", spec.recurrence.clone()),
        ("Enabled", bool_wire(spec.enabled)),
        (
            "RoomUUID",
            canonical_uid(&spec.room_uid).context("invalid Sonos alarm room")?,
        ),
        ("ProgramURI", spec.program_uri.clone()),
        ("ProgramMetaData", spec.program_metadata.clone()),
        ("PlayMode", spec.play_mode.clone()),
        ("Volume", spec.volume.to_string()),
        ("IncludeLinkedZones", bool_wire(spec.include_linked_zones)),
    ]);
    let borrowed = arguments
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect::<Vec<_>>();
    let values = upnp::soap_action(
        client,
        service,
        if id.is_some() {
            "UpdateAlarm"
        } else {
            "CreateAlarm"
        },
        &borrowed,
    )
    .await?;
    if let Some(id) = id {
        Ok(id)
    } else {
        values
            .get("AssignedID")
            .context("Sonos did not return the created alarm id")?
            .parse()
            .context("Sonos returned an invalid alarm id")
    }
}

pub async fn destroy_alarm(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
    id: u32,
) -> Result<()> {
    let service = device
        .service("AlarmClock")
        .context("Sonos player has no AlarmClock service")?;
    let id = id.to_string();
    upnp::soap_action(client, service, "DestroyAlarm", &[("ID", &id)]).await?;
    Ok(())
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
    let start_time = attribute(b"StartTime", 16)?;
    let start_time = if start_time.is_empty() {
        attribute(b"StartLocalTime", 16)?
    } else {
        start_time
    };
    let duration = attribute(b"Duration", 16)?;
    anyhow::ensure!(
        valid_time(&start_time) && (duration.is_empty() || valid_time(&duration)),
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
        room_uid: canonical_uid(&attribute(b"RoomUUID", 128)?)
            .context("invalid Sonos alarm room")?,
        program_uri: attribute(b"ProgramURI", 2048)?,
        program_metadata: attribute(b"ProgramMetaData", 64 * 1024)?,
        play_mode: attribute(b"PlayMode", 32)?,
        volume,
        include_linked_zones: boolean(&attribute(b"IncludeLinkedZones", 8)?)
            .context("invalid Sonos linked-zone alarm state")?,
    })
}

fn validate_spec(spec: &SonosAlarmSpec) -> Result<()> {
    anyhow::ensure!(
        valid_time(&spec.start_time),
        "invalid Sonos alarm start time"
    );
    anyhow::ensure!(
        spec.duration.is_empty() || valid_time(&spec.duration),
        "invalid Sonos alarm duration"
    );
    anyhow::ensure!(
        valid_recurrence(&spec.recurrence),
        "invalid Sonos alarm recurrence"
    );
    anyhow::ensure!(spec.volume <= 100, "invalid Sonos alarm volume");
    anyhow::ensure!(
        canonical_uid(&spec.room_uid).is_some(),
        "invalid Sonos alarm room"
    );
    anyhow::ensure!(
        !spec.program_uri.is_empty()
            && spec.program_uri.len() <= 2_048
            && !spec.program_uri.chars().any(char::is_control),
        "invalid Sonos alarm programme URI"
    );
    anyhow::ensure!(
        spec.program_metadata.len() <= 64 * 1024 && !spec.program_metadata.contains("<!DOCTYPE"),
        "invalid Sonos alarm metadata"
    );
    anyhow::ensure!(
        super::SonosPlayMode::parse(&spec.play_mode).is_some(),
        "invalid Sonos alarm play mode"
    );
    Ok(())
}

fn valid_recurrence(value: &str) -> bool {
    matches!(value, "DAILY" | "ONCE" | "WEEKDAYS" | "WEEKENDS")
        || value.strip_prefix("ON_").is_some_and(|days| {
            !days.is_empty()
                && days.len() <= 7
                && days.bytes().all(|day| matches!(day, b'0'..=b'6'))
        })
}

fn bool_wire(value: bool) -> String {
    u8::from(value).to_string()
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
        assert_eq!(alarms[0].room_uid, "RINCON_A01400");
    }

    #[test]
    fn rejects_invalid_alarm_values_and_xml_entities() {
        assert!(parse(r#"<Alarms><Alarm ID="1" StartLocalTime="25:00:00" Duration="00:00:00" Recurrence="DAILY" Enabled="1" RoomUUID="R" ProgramURI="" PlayMode="NORMAL" Volume="20" IncludeLinkedZones="0"/></Alarms>"#).is_err());
        assert!(parse("<!DOCTYPE alarms><Alarms/>").is_err());
    }

    #[test]
    fn accepts_one_shot_and_custom_weekday_alarm_specs() {
        let spec = SonosAlarmSpec {
            start_time: "07:30:00".into(),
            duration: String::new(),
            recurrence: "ON_135".into(),
            enabled: true,
            room_uid: "uuid:rincon_a01400".into(),
            program_uri: "x-rincon-buzzer:0".into(),
            program_metadata: String::new(),
            play_mode: "NORMAL".into(),
            volume: 25,
            include_linked_zones: false,
        };
        assert!(validate_spec(&spec).is_ok());
        let mut invalid = spec;
        invalid.recurrence = "ON_78".into();
        assert!(validate_spec(&invalid).is_err());
    }
}

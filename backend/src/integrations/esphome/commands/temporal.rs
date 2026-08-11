use super::helpers::{number_value, text};
use crate::{domain::CapabilityValue, integrations::esphome::Entity};
use anyhow::{Context, Result};
use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};
use esphome_native_api::{
    parser::ProtoMessage,
    proto::{DateCommandRequest, DateTimeCommandRequest, TimeCommandRequest},
};

pub(super) fn date(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    let parsed =
        NaiveDate::parse_from_str(text(value)?, "%Y-%m-%d").context("date must use YYYY-MM-DD")?;
    Ok(ProtoMessage::DateCommandRequest(DateCommandRequest {
        key: entity.key,
        year: u32::try_from(parsed.year()).context("date year is invalid")?,
        month: parsed.month(),
        day: parsed.day(),
        device_id: entity.device_id,
    }))
}

pub(super) fn time(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    let raw = text(value)?;
    let parsed = NaiveTime::parse_from_str(raw, "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(raw, "%H:%M"))
        .context("time must use HH:MM or HH:MM:SS")?;
    Ok(ProtoMessage::TimeCommandRequest(TimeCommandRequest {
        key: entity.key,
        hour: parsed.hour(),
        minute: parsed.minute(),
        second: parsed.second(),
        device_id: entity.device_id,
    }))
}

pub(super) fn datetime(entity: &Entity, value: &CapabilityValue) -> Result<ProtoMessage> {
    let seconds = number_value(value)?.round();
    anyhow::ensure!(
        (0.0..=f64::from(u32::MAX)).contains(&seconds),
        "timestamp is outside ESPHome range"
    );
    Ok(ProtoMessage::DateTimeCommandRequest(
        DateTimeCommandRequest {
            key: entity.key,
            epoch_seconds: seconds as u32,
            device_id: entity.device_id,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::esphome::EntityKind;

    #[test]
    fn encodes_iso_dates() {
        let entity = Entity {
            key: 1,
            device_id: 0,
            kind: EntityKind::Date,
            object_id: "date".into(),
            name: "Date".into(),
            device_class: String::new(),
            unit: None,
            options: Vec::new(),
            features: 0,
        };
        assert!(
            matches!(date(&entity, &CapabilityValue::Text("2026-08-11".into())).expect("date"), ProtoMessage::DateCommandRequest(value) if value.month == 8 && value.day == 11)
        );
    }
}

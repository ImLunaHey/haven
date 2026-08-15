use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::reolink_models::ReolinkRecordingInfo;

use super::{Client, ReolinkError};

const MAX_RECORDINGS: usize = 200;

#[derive(Debug, Clone)]
pub struct Recording {
    pub info: ReolinkRecordingInfo,
    pub(super) filename: String,
    pub(super) requires_nvr_download: bool,
    start_local: NaiveDateTime,
    end_local: NaiveDateTime,
}

impl Client {
    pub async fn recordings(&self, channel: u8) -> Result<Vec<Recording>, ReolinkError> {
        let context = self
            .batch(vec![
                json!({"cmd":"GetTime","action":0,"param":{}}),
                json!({"cmd":"GetDevInfo","action":0,"param":{}}),
            ])
            .await?;
        let utc_now = Utc::now().naive_utc();
        let end = device_time(&context).unwrap_or(utc_now);
        let utc_offset = bounded_utc_offset(end - utc_now);
        let start = end - Duration::days(7);
        let response = self
            .batch(vec![json!({
                "cmd":"Search",
                "action":0,
                "param":{"Search":{
                    "channel":channel,
                    "onlyStatus":0,
                    "streamType":"main",
                    "StartTime":reolink_time(start),
                    "EndTime":reolink_time(end)
                }}
            })])
            .await?;
        if response.first().is_none_or(|item| {
            item.get("cmd").and_then(Value::as_str) != Some("Search")
                || item.get("code").and_then(Value::as_i64) != Some(0)
        }) {
            return Err(ReolinkError::UnsupportedCommand);
        }
        let requires_nvr_download = is_nvr(&context);
        let files = response
            .iter()
            .find(|item| {
                item.get("cmd").and_then(Value::as_str) == Some("Search")
                    && item.get("code").and_then(Value::as_i64) == Some(0)
            })
            .and_then(|item| item.pointer("/value/SearchResult/File"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut recordings = files
            .iter()
            .filter_map(|file| recording(channel, file, requires_nvr_download, utc_offset))
            .collect::<Vec<_>>();
        recordings.sort_by_key(|recording| std::cmp::Reverse(recording.info.started_at));
        recordings.truncate(MAX_RECORDINGS);
        Ok(recordings)
    }

    pub async fn recording(
        &self,
        channel: u8,
        id: &str,
    ) -> Result<Option<Recording>, ReolinkError> {
        Ok(self
            .recordings(channel)
            .await?
            .into_iter()
            .find(|recording| recording.info.id == id))
    }

    pub async fn recording_media(
        &self,
        channel: u8,
        recording: &Recording,
        range: Option<&str>,
    ) -> Result<reqwest::Response, ReolinkError> {
        let source = if recording.requires_nvr_download {
            self.prepare_nvr_download(channel, recording).await?
        } else {
            recording.filename.clone()
        };
        self.authenticated_get(
            &[
                ("cmd", "Download".into()),
                ("source", source),
                ("output", format!("haven-{}.mp4", recording.info.id)),
            ],
            range,
        )
        .await
    }

    async fn prepare_nvr_download(
        &self,
        channel: u8,
        recording: &Recording,
    ) -> Result<String, ReolinkError> {
        let response = self
            .batch(vec![json!({
                "cmd":"NvrDownload",
                "action":1,
                "param":{"NvrDownload":{
                    "channel":channel,
                    "iLogicChannel":0,
                    "streamType":recording.info.stream,
                    "StartTime":reolink_time(recording.start_local),
                    "EndTime":reolink_time(recording.end_local)
                }}
            })])
            .await?;
        response
            .first()
            .and_then(|item| item.pointer("/value/fileList"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|file| {
                let name = safe_filename(file.get("fileName")?.as_str()?)?;
                let size = file
                    .get("fileSize")?
                    .as_u64()
                    .or_else(|| file.get("fileSize")?.as_str()?.parse::<u64>().ok())?;
                Some((size, name))
            })
            .max_by_key(|(size, _)| *size)
            .map(|(_, name)| name)
            .ok_or_else(|| ReolinkError::InvalidResponse("NVR produced no recording file".into()))
    }
}

fn recording(
    channel: u8,
    value: &Value,
    requires_nvr_download: bool,
    utc_offset: Duration,
) -> Option<Recording> {
    let start_local = parse_naive_time(value.get("StartTime")?)?;
    let end_local = parse_naive_time(value.get("EndTime")?)?;
    let started_at = Utc.from_utc_datetime(&(start_local - utc_offset));
    let ended_at = Utc.from_utc_datetime(&(end_local - utc_offset));
    if ended_at <= started_at {
        return None;
    }
    let filename = safe_filename(value.get("name")?.as_str()?)?;
    let stream = value
        .get("type")
        .and_then(Value::as_str)
        .filter(|value| matches!(*value, "main" | "sub"))
        .unwrap_or("main")
        .to_owned();
    let identity = format!(
        "{channel}|{filename}|{}|{}",
        started_at.timestamp(),
        ended_at.timestamp()
    );
    Some(Recording {
        info: ReolinkRecordingInfo {
            id: Uuid::new_v5(&Uuid::NAMESPACE_OID, identity.as_bytes()).to_string(),
            started_at,
            ended_at,
            size_bytes: value
                .get("size")
                .and_then(|value| value.as_u64().or_else(|| value.as_str()?.parse().ok())),
            width: value
                .get("width")
                .and_then(Value::as_u64)
                .and_then(|value| value.try_into().ok()),
            height: value
                .get("height")
                .and_then(Value::as_u64)
                .and_then(|value| value.try_into().ok()),
            stream,
        },
        filename,
        requires_nvr_download,
        start_local,
        end_local,
    })
}

fn safe_filename(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty() && value.len() <= 512 && !value.chars().any(char::is_control))
        .then(|| value.to_owned())
}

fn is_nvr(responses: &[Value]) -> bool {
    let info = responses
        .iter()
        .find(|item| item.get("cmd").and_then(Value::as_str) == Some("GetDevInfo"))
        .and_then(|item| item.pointer("/value/DevInfo"));
    ["exactType", "type"].iter().any(|key| {
        info.and_then(|info| info.get(*key))
            .and_then(Value::as_str)
            .is_some_and(|value| matches!(value, "NVR" | "WIFI_NVR" | "HOMEHUB"))
    })
}

fn device_time(responses: &[Value]) -> Option<NaiveDateTime> {
    let value = responses
        .iter()
        .find(|item| item.get("cmd").and_then(Value::as_str) == Some("GetTime"))?
        .pointer("/value/Time")?;
    parse_naive_time(value)
}

fn parse_naive_time(value: &Value) -> Option<NaiveDateTime> {
    let date = NaiveDate::from_ymd_opt(
        value.get("year")?.as_i64()?.try_into().ok()?,
        value.get("mon")?.as_u64()?.try_into().ok()?,
        value.get("day")?.as_u64()?.try_into().ok()?,
    )?;
    let time = NaiveTime::from_hms_opt(
        value.get("hour")?.as_u64()?.try_into().ok()?,
        value.get("min")?.as_u64()?.try_into().ok()?,
        value.get("sec")?.as_u64()?.try_into().ok()?,
    )?;
    Some(NaiveDateTime::new(date, time))
}

fn bounded_utc_offset(value: Duration) -> Duration {
    let seconds = value.num_seconds().clamp(-14 * 3_600, 14 * 3_600);
    Duration::minutes((seconds as f64 / 900.0).round() as i64 * 15)
}

fn reolink_time(value: NaiveDateTime) -> Value {
    json!({
        "year": value.format("%Y").to_string().parse::<u16>().unwrap_or_default(),
        "mon": value.format("%m").to_string().parse::<u8>().unwrap_or_default(),
        "day": value.format("%d").to_string().parse::<u8>().unwrap_or_default(),
        "hour": value.format("%H").to_string().parse::<u8>().unwrap_or_default(),
        "min": value.format("%M").to_string().parse::<u8>().unwrap_or_default(),
        "sec": value.format("%S").to_string().parse::<u8>().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_bounded_recording_metadata_to_opaque_ids() {
        let value = json!({
            "StartTime":{"year":2026,"mon":8,"day":15,"hour":10,"min":0,"sec":0},
            "EndTime":{"year":2026,"mon":8,"day":15,"hour":10,"min":2,"sec":0},
            "name":"/mnt/sda/RecM02_20260815_100000.mp4",
            "size":"12000","width":2560,"height":1440,"type":"main"
        });
        let recording = recording(2, &value, true, Duration::zero()).expect("recording");
        assert_eq!(recording.info.size_bytes, Some(12_000));
        assert_eq!(recording.info.width, Some(2560));
        assert!(Uuid::parse_str(&recording.info.id).is_ok());
        assert!(recording.requires_nvr_download);
    }

    #[test]
    fn recognizes_nvr_types_without_guessing_from_channel_count() {
        assert!(is_nvr(&[
            json!({"cmd":"GetDevInfo","value":{"DevInfo":{"exactType":"NVR","channelNum":8}}})
        ]));
        assert!(!is_nvr(&[
            json!({"cmd":"GetDevInfo","value":{"DevInfo":{"exactType":"IPC","channelNum":2}}})
        ]));
    }

    #[test]
    fn rejects_unbounded_or_invalid_recording_files() {
        assert!(safe_filename("").is_none());
        assert!(safe_filename("bad\nfile").is_none());
        assert!(safe_filename(&"x".repeat(513)).is_none());
    }

    #[test]
    fn converts_device_local_recording_times_to_utc() {
        let value = json!({
            "StartTime":{"year":2026,"mon":8,"day":15,"hour":10,"min":0,"sec":0},
            "EndTime":{"year":2026,"mon":8,"day":15,"hour":10,"min":2,"sec":0},
            "name":"clip.mp4","type":"main"
        });
        let recording = recording(0, &value, false, Duration::hours(2)).expect("recording");
        assert_eq!(
            recording.info.started_at.to_rfc3339(),
            "2026-08-15T08:00:00+00:00"
        );
        assert_eq!(
            bounded_utc_offset(Duration::seconds(7_110)),
            Duration::hours(2)
        );
    }
}

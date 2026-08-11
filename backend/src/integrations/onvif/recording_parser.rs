use super::{
    recording::{Recording, RecordingStatus, RecordingTrack, RecordingTrackType},
    xml,
};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};

const MAX_RECORDINGS: usize = 64;

pub(super) fn parse_recordings(payload: &str, entry_name: &str) -> Result<Vec<Recording>> {
    let elements = xml::elements(payload, 2 * 1024 * 1024)?;
    let entry_count = elements
        .iter()
        .filter(|element| element.path.last().is_some_and(|name| name == entry_name))
        .count();
    (0..entry_count.min(MAX_RECORDINGS))
        .filter_map(|occurrence| {
            recording_from_occurrence(&elements, entry_name, occurrence).transpose()
        })
        .collect()
}

fn recording_from_occurrence(
    elements: &[xml::ElementValue],
    entry_name: &str,
    occurrence: usize,
) -> Result<Option<Recording>> {
    let mut current_occurrence = 0;
    let mut recording = Recording::default();
    let mut tracks = Vec::<RecordingTrack>::new();
    let mut current_track = None::<RecordingTrack>;
    for element in elements {
        if !element.path.iter().any(|name| name == entry_name) {
            continue;
        }
        if element.path.last().is_some_and(|name| name == entry_name) {
            if current_occurrence == occurrence {
                break;
            }
            current_occurrence += 1;
        } else if current_occurrence == occurrence {
            apply_recording_value(element, &mut recording, &mut current_track, &mut tracks)?;
        }
    }
    if let Some(track) = current_track {
        tracks.push(track);
    }
    recording.tracks = tracks.into_iter().take(16).collect();
    Ok((!recording.token.is_empty()).then_some(recording))
}

fn apply_recording_value(
    element: &xml::ElementValue,
    recording: &mut Recording,
    current_track: &mut Option<RecordingTrack>,
    tracks: &mut Vec<RecordingTrack>,
) -> Result<()> {
    let Some(name) = element.path.last().map(String::as_str) else {
        return Ok(());
    };
    let in_track = element.path.iter().any(|part| part == "Track");
    if name == "TrackToken" && in_track {
        if let Some(track) = current_track.take() {
            tracks.push(track);
        }
        *current_track = Some(RecordingTrack {
            token: bounded_text(&element.text, 256).unwrap_or_default(),
            ..Default::default()
        });
    } else if let Some(track) = current_track.as_mut()
        && in_track
    {
        apply_track_value(track, name, &element.text)?;
    } else {
        apply_summary_value(recording, element, name)?;
    }
    Ok(())
}

fn apply_summary_value(
    recording: &mut Recording,
    element: &xml::ElementValue,
    name: &str,
) -> Result<()> {
    let in_source = element.path.iter().any(|part| part == "Source");
    match name {
        "RecordingToken" => recording.token = bounded_text(&element.text, 256).unwrap_or_default(),
        "Name" if in_source => recording.name = bounded_text(&element.text, 200),
        "Location" if in_source => recording.location = bounded_text(&element.text, 500),
        "Description" if in_source => recording.description = bounded_text(&element.text, 1_000),
        "Content" => recording.content = bounded_text(&element.text, 1_000),
        "MaximumRetentionTime" => {
            recording.maximum_retention_time = bounded_text(&element.text, 64)
        }
        "EarliestRecording" => recording.earliest_recording = parse_time(&element.text)?,
        "LatestRecording" => recording.latest_recording = parse_time(&element.text)?,
        "RecordingStatus" => recording.status = Some(recording_status(&element.text)),
        _ => {}
    }
    Ok(())
}

fn apply_track_value(track: &mut RecordingTrack, name: &str, value: &str) -> Result<()> {
    match name {
        "TrackType" => track.kind = Some(track_type(value)),
        "Description" => track.description = bounded_text(value, 500),
        "DataFrom" => track.data_from = parse_time(value)?,
        "DataTo" => track.data_to = parse_time(value)?,
        _ => {}
    }
    Ok(())
}

fn parse_time(value: &str) -> Result<Option<DateTime<Utc>>> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        DateTime::parse_from_rfc3339(value)
            .context("recording returned an invalid timestamp")?
            .with_timezone(&Utc),
    ))
}

fn recording_status(value: &str) -> RecordingStatus {
    match value.trim().to_ascii_lowercase().as_str() {
        "initiated" => RecordingStatus::Initiated,
        "recording" => RecordingStatus::Recording,
        "stopped" => RecordingStatus::Stopped,
        "removing" => RecordingStatus::Removing,
        "removed" => RecordingStatus::Removed,
        _ => RecordingStatus::Unknown,
    }
}

fn track_type(value: &str) -> RecordingTrackType {
    match value.trim().to_ascii_lowercase().as_str() {
        "video" => RecordingTrackType::Video,
        "audio" => RecordingTrackType::Audio,
        "metadata" => RecordingTrackType::Metadata,
        "extended" => RecordingTrackType::Extended,
        _ => RecordingTrackType::Unknown,
    }
}

fn bounded_text(value: &str, maximum: usize) -> Option<String> {
    let value = value.trim();
    (!value.is_empty() && value.len() <= maximum).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_control_and_search_recording_shapes() {
        let direct = parse_recordings(r#"<GetRecordingsResponse><RecordingItem><RecordingToken>front</RecordingToken><Configuration><Source><Name>Front door</Name><Location>Entrance</Location><Description>Door camera</Description></Source><Content>Entry archive</Content><MaximumRetentionTime>P30D</MaximumRetentionTime></Configuration><Tracks><Track><TrackToken>video</TrackToken><Configuration><TrackType>Video</TrackType><Description>Main stream</Description></Configuration></Track><Track><TrackToken>audio</TrackToken><Configuration><TrackType>Audio</TrackType><Description>Microphone</Description></Configuration></Track></Tracks></RecordingItem></GetRecordingsResponse>"#, "RecordingItem").expect("recordings");
        assert_eq!(direct.len(), 1);
        assert_eq!(direct[0].name.as_deref(), Some("Front door"));
        assert_eq!(direct[0].maximum_retention_time.as_deref(), Some("P30D"));
        assert_eq!(direct[0].tracks.len(), 2);
        assert_eq!(direct[0].tracks[0].kind, Some(RecordingTrackType::Video));

        let searched = parse_recordings(r#"<GetRecordingSearchResultsResponse><ResultList><SearchState>Completed</SearchState><RecordingInformation><RecordingToken>front</RecordingToken><Source><Name>Front door</Name><Location>Entrance</Location><Description>Door camera</Description></Source><EarliestRecording>2026-08-01T10:00:00Z</EarliestRecording><LatestRecording>2026-08-11T10:00:00Z</LatestRecording><Content>Entry archive</Content><Track><TrackToken>video</TrackToken><TrackType>Video</TrackType><Description>Main stream</Description><DataFrom>2026-08-01T10:00:00Z</DataFrom><DataTo>2026-08-11T10:00:00Z</DataTo></Track><RecordingStatus>Recording</RecordingStatus></RecordingInformation></ResultList></GetRecordingSearchResultsResponse>"#, "RecordingInformation").expect("search results");
        assert_eq!(searched[0].status, Some(RecordingStatus::Recording));
        assert_eq!(searched[0].tracks[0].data_to, searched[0].latest_recording);
    }
}

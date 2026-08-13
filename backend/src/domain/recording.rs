use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RecordingState {
    Recorded,
    Estimated,
    Reconstructed,
    Missing,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RecordingMissingReason {
    HavenOffline,
    DeviceUnavailable,
    SourceUnavailable,
    DatabaseUnavailable,
    Unknown,
}

#[cfg(test)]
impl RecordingMissingReason {
    const fn label(self) -> &'static str {
        match self {
            Self::HavenOffline => "Haven was offline",
            Self::DeviceUnavailable => "Device was unavailable",
            Self::SourceUnavailable => "Recording source was unavailable",
            Self::DatabaseUnavailable => "Recording database was unavailable",
            Self::Unknown => "No recording was received",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_have_user_facing_labels_without_protocol_names() {
        assert_eq!(
            RecordingMissingReason::DeviceUnavailable.label(),
            "Device was unavailable"
        );
        assert_eq!(
            RecordingMissingReason::HavenOffline.label(),
            "Haven was offline"
        );
    }
}

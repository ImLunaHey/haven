//! ONVIF protocol boundary: discovery and SOAP details stay below this module.

mod auxiliary;
mod device;
mod discovery;
mod events;
mod imaging;
mod media;
mod media2;
mod ptz;
mod recording;
mod recording_parser;
mod replay;
mod security;
mod soap;
mod xml;

pub use auxiliary::{commands as ptz_auxiliary_commands, send as send_auxiliary_command};
pub use device::{DeviceInformation, ServiceEndpoints, capabilities, information};
pub use discovery::{DiscoveredCamera, discover};
pub use events::{
    OnvifEvent, PullPointSubscription, create_pull_point, pull_messages, renew_pull_point,
    unsubscribe_pull_point,
};
pub use imaging::{
    AutoFocusMode, FloatRange as ImagingFloatRange, ImagingOptions, ImagingSetting,
    ImagingSettings, ImagingSnapshot, IrCutFilterMode, set as set_imaging,
    snapshot as imaging_snapshot,
};
pub use media::{
    MediaProfile, MediaVersion, profiles as media1_profiles, snapshot_uri as media1_snapshot_uri,
    stream_uri as media1_stream_uri,
};
pub use media2::{
    profiles as media2_profiles, snapshot_uri as media2_snapshot_uri,
    stream_uri as media2_stream_uri,
};
pub use ptz::{PtzCommand, PtzPreset, PtzVector, command as ptz_command, presets as ptz_presets};
pub use recording::{
    Recording, RecordingInventory, RecordingStatus, RecordingTrack, RecordingTrackType,
    id as recording_id, inventory as recording_inventory,
};
pub use replay::uri as replay_uri;
pub use soap::{Credentials, ServiceClient};

pub fn address(endpoint_reference: &str) -> String {
    let identity = endpoint_reference
        .trim()
        .strip_prefix("urn:uuid:")
        .or_else(|| endpoint_reference.trim().strip_prefix("uuid:"))
        .unwrap_or(endpoint_reference.trim())
        .to_ascii_lowercase();
    format!("onvif:{identity}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_identity_is_protocol_scoped_and_stable() {
        assert_eq!(address("urn:uuid:ABC-123"), "onvif:abc-123");
        assert_eq!(address("uuid:ABC-123"), "onvif:abc-123");
    }
}

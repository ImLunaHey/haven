use super::upnp::UpnpDevice;

mod alarms;
mod command_authoring;
mod commands;
mod favorites;
mod state;
mod topology;

pub use alarms::{SonosAlarm, SonosAlarmSpec, destroy_alarm, list_alarms, save_alarm};
pub use commands::{SonosCommand, SonosPlayMode, execute, queue_url};
pub use favorites::{SonosFavorite, list_favorites};
pub use state::observe;
pub use topology::{SonosGroup, SonosMember, SonosTopology, topology};

pub fn is_sonos(device: &UpnpDevice) -> bool {
    device
        .manufacturer
        .as_deref()
        .is_some_and(|manufacturer| manufacturer.eq_ignore_ascii_case("Sonos, Inc."))
        || device
            .manufacturer
            .as_deref()
            .is_some_and(|manufacturer| manufacturer.eq_ignore_ascii_case("Sonos"))
        || (device.device_type.contains(":ZonePlayer:")
            && canonical_uid(&device.udn).is_some_and(|uid| uid.starts_with("RINCON_")))
}

pub fn address(udn: &str) -> Option<String> {
    canonical_uid(udn).map(|uid| format!("sonos:{uid}"))
}

pub(crate) fn canonical_uid(value: &str) -> Option<String> {
    let value = value.trim();
    let value = value
        .strip_prefix("uuid:")
        .or_else(|| value.strip_prefix("UUID:"))
        .unwrap_or(value);
    (!value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-')))
    .then(|| value.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(manufacturer: Option<&str>, device_type: &str, udn: &str) -> UpnpDevice {
        UpnpDevice {
            udn: udn.into(),
            name: "Lounge".into(),
            manufacturer: manufacturer.map(str::to_owned),
            model: Some("Sonos One".into()),
            location: reqwest::Url::parse("http://10.0.0.20:1400/xml/device_description.xml")
                .expect("url"),
            device_type: device_type.into(),
            services: Vec::new(),
        }
    }

    #[test]
    fn identifies_sonos_without_treating_every_renderer_as_sonos() {
        assert!(is_sonos(&device(
            Some("Sonos, Inc."),
            "urn:schemas-upnp-org:device:ZonePlayer:1",
            "uuid:RINCON_ABC01400"
        )));
        assert!(!is_sonos(&device(
            Some("Other"),
            "urn:schemas-upnp-org:device:MediaRenderer:1",
            "uuid:renderer"
        )));
    }

    #[test]
    fn protocol_identity_is_canonical_and_rejects_unsafe_values() {
        assert_eq!(
            address("uuid:rincon_abc01400"),
            Some("sonos:RINCON_ABC01400".into())
        );
        assert_eq!(address("uuid:bad/value"), None);
    }
}

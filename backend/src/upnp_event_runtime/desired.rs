use crate::integrations::upnp;
use std::collections::{HashMap, HashSet};

const MAX_SUBSCRIPTIONS: usize = 256;

#[derive(Clone)]
pub(super) struct DesiredSubscription {
    pub(super) key: String,
    pub(super) address: String,
    pub(super) event_url: reqwest::Url,
}

pub(super) fn desired_subscriptions(
    devices: &[upnp::UpnpDevice],
    address_of: fn(&upnp::UpnpDevice) -> Option<String>,
) -> HashMap<String, DesiredSubscription> {
    let mut seen = HashSet::new();
    let mut subscriptions = HashMap::new();
    for device in devices {
        let Some(address) = address_of(device) else {
            continue;
        };
        for service in &device.services {
            let Some(event_url) = service.event_sub_url.clone() else {
                continue;
            };
            let key = format!("{address}|{event_url}");
            if seen.insert(key.clone()) {
                subscriptions.insert(
                    key.clone(),
                    DesiredSubscription {
                        key,
                        address: address.clone(),
                        event_url,
                    },
                );
            }
            if subscriptions.len() >= MAX_SUBSCRIPTIONS {
                return subscriptions;
            }
        }
    }
    subscriptions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desired_services_are_bounded_and_deduplicated() {
        let event_url = reqwest::Url::parse("http://10.0.0.2/events").expect("event URL");
        let device = upnp::UpnpDevice {
            udn: "uuid:renderer".into(),
            name: "Renderer".into(),
            manufacturer: None,
            model: None,
            location: reqwest::Url::parse("http://10.0.0.2/device.xml").expect("location"),
            device_type: "MediaRenderer".into(),
            services: vec![
                upnp::Service {
                    service_type: "AVTransport".into(),
                    scpd_url: None,
                    control_url: reqwest::Url::parse("http://10.0.0.2/control").expect("control"),
                    event_sub_url: Some(event_url.clone()),
                },
                upnp::Service {
                    service_type: "RenderingControl".into(),
                    scpd_url: None,
                    control_url: reqwest::Url::parse("http://10.0.0.2/render").expect("control"),
                    event_sub_url: Some(event_url),
                },
            ],
        };
        let desired = desired_subscriptions(&[device], |device| Some(upnp::address(&device.udn)));
        assert_eq!(desired.len(), 1);
        assert_eq!(
            desired.values().next().map(|item| item.address.as_str()),
            Some("upnp:renderer")
        );
    }
}

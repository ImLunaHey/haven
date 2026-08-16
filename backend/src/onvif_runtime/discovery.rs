use crate::{
    AppState,
    domain::{CapabilityKind, CapabilityValue},
    integrations::{self, ObservedCapability, onvif},
    record_discovery,
};
use chrono::Utc;

pub(super) async fn scan(state: &AppState, search_seconds: u64) -> anyhow::Result<()> {
    let discovered = onvif::discover(search_seconds).await?;
    for camera in discovered {
        let address = onvif::address(&camera.endpoint_reference);
        record_discovery(
            state,
            integrations::DiscoveredDevice {
                address,
                name: discovery_name(&camera),
                protocol: "onvif".into(),
                manufacturer: None,
                model: Some("ONVIF network camera".into()),
                last_seen: Utc::now(),
                rssi: None,
                observations: vec![ObservedCapability {
                    name: None,
                    kind: CapabilityKind::Connectivity,
                    value: CapabilityValue::Boolean(true),
                    unit: None,
                    writable: false,
                    options: vec![],
                }],
                scope: integrations::DiscoveryScope::Room,
                provider: None,
            },
        )
        .await;
    }
    Ok(())
}

fn discovery_name(camera: &onvif::DiscoveredCamera) -> String {
    camera
        .scopes
        .iter()
        .find_map(|scope| scope.split("/name/").nth(1))
        .filter(|name| !name.is_empty() && name.len() <= 100)
        .map(|name| name.replace(['_', '+'], " "))
        .unwrap_or_else(|| {
            camera
                .device_service
                .host_str()
                .map_or_else(|| "ONVIF camera".into(), |host| format!("Camera {host}"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Url;

    #[test]
    fn uses_human_scope_names_without_protocol_ids() {
        let camera = onvif::DiscoveredCamera {
            endpoint_reference: "urn:uuid:secret".into(),
            device_service: Url::parse("http://10.0.0.20/onvif/device_service").expect("URL"),
            scopes: vec!["onvif://www.onvif.org/name/Front_Door".into()],
        };
        assert_eq!(discovery_name(&camera), "Front Door");
    }
}

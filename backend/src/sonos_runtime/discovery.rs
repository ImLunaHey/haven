use crate::{
    config::{SonosConfig, UpnpConfig},
    integrations::{sonos, upnp::UpnpDevice},
};

pub(super) async fn scan(config: &SonosConfig) -> anyhow::Result<Vec<UpnpDevice>> {
    let mut devices = crate::integrations::upnp::discover(&upnp_config(config)).await?;
    devices.retain(sonos::is_sonos);
    devices.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(devices)
}

fn upnp_config(config: &SonosConfig) -> UpnpConfig {
    UpnpConfig {
        enabled: true,
        scan_seconds: config.scan_seconds,
        search_seconds: config.search_seconds,
        timeout_seconds: config.timeout_seconds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_uses_every_hot_reloadable_network_bound() {
        let config = SonosConfig {
            enabled: true,
            scan_seconds: 90,
            search_seconds: 4,
            poll_seconds: 12,
            timeout_seconds: 7,
        };
        let upnp = upnp_config(&config);
        assert!(upnp.enabled);
        assert_eq!(upnp.scan_seconds, 90);
        assert_eq!(upnp.search_seconds, 4);
        assert_eq!(upnp.timeout_seconds, 7);
    }
}

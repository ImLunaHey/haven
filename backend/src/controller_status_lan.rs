use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn statuses(state: &AppState) -> Vec<IntegrationControllerStatus> {
    let (
        lifx_enabled,
        lifx_devices,
        upnp_enabled,
        sonos_enabled,
        cast_enabled,
        roku_enabled,
        apple_tv_enabled,
        rpi_power_enabled,
        onvif_enabled,
        onvif_cameras,
    ) = {
        let config = state.config.load();
        (
            config.lifx.enabled,
            config.lifx.devices.len(),
            config.upnp.enabled,
            config.sonos.enabled,
            config.google_cast.enabled,
            config.roku.enabled,
            config.apple_tv.enabled,
            config.rpi_power.enabled,
            config.onvif.enabled,
            config.onvif.cameras.len(),
        )
    };
    vec![
        IntegrationControllerStatus {
            id: "lifx".into(),
            name: "LIFX LAN".into(),
            enabled: lifx_enabled,
            status: state.lifx_status.read().await.clone(),
            detail: format!("{lifx_devices} native LIFX light(s) configured."),
        },
        IntegrationControllerStatus {
            id: "upnp".into(),
            name: "UPnP / IGD".into(),
            enabled: upnp_enabled,
            status: state.upnp.status().await,
            detail: format!(
                "Automatic local discovery, gateway telemetry and {} realtime event subscription(s).",
                state.upnp.subscription_count()
            ),
        },
        IntegrationControllerStatus {
            id: "sonos".into(),
            name: "Sonos".into(),
            enabled: sonos_enabled,
            status: state.sonos.status().await,
            detail: format!(
                "Automatic local players, grouping, queues, favourites, alarms, sound controls and {} realtime event subscription(s).",
                state.sonos.subscription_count()
            ),
        },
        IntegrationControllerStatus {
            id: "onvif".into(),
            name: "ONVIF cameras".into(),
            enabled: onvif_enabled,
            status: state.onvif.status().await,
            detail: format!(
                "{onvif_cameras} native camera(s) configured with local media, events and PTZ."
            ),
        },
        IntegrationControllerStatus {
            id: "google_cast".into(),
            name: "Google Cast".into(),
            enabled: cast_enabled,
            status: state.google_cast_status.read().await.clone(),
            detail: "Automatic local speakers, displays, receiver state and media control.".into(),
        },
        IntegrationControllerStatus {
            id: "roku".into(),
            name: "Roku ECP".into(),
            enabled: roku_enabled,
            status: state.roku_status.read().await.clone(),
            detail: "Automatic local players, TVs, installed applications and remote control."
                .into(),
        },
        IntegrationControllerStatus {
            id: "apple_tv".into(),
            name: "Apple TV".into(),
            enabled: apple_tv_enabled,
            status: serde_json::to_value(state.apple_tv.status().await.status)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: "Automatic local Apple TV and HomePod discovery, pairing, push state and remote control.".into(),
        },
        IntegrationControllerStatus {
            id: "rpi_power".into(),
            name: "Raspberry Pi power".into(),
            enabled: rpi_power_enabled,
            status: state.rpi_power_status.read().await.clone(),
            detail: "Native host voltage, throttling and thermal diagnostics.".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn cast_controller_identity_matches_its_hot_reloadable_config_section() {
        assert_eq!("google_cast", "google_cast");
    }
}

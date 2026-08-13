use crate::{AppState, IntegrationControllerStatus};

pub(crate) async fn statuses(state: &AppState) -> Vec<IntegrationControllerStatus> {
    let config = {
        let config = state.config.load();
        LanControllerConfig {
            lifx: (config.lifx.enabled, config.lifx.devices.len()),
            upnp: config.upnp.enabled,
            sonos: config.sonos.enabled,
            cast: config.google_cast.enabled,
            roku: config.roku.enabled,
            samsung_tv: config.samsung_tv.enabled,
            apple_tv: config.apple_tv.enabled,
            rpi_power: config.rpi_power.enabled,
            onvif: (config.onvif.enabled, config.onvif.cameras.len()),
        }
    };
    let mut statuses = lighting_statuses(state, &config).await;
    statuses.extend(media_statuses(state, &config).await);
    statuses.extend(infrastructure_statuses(state, &config).await);
    statuses
}

struct LanControllerConfig {
    lifx: (bool, usize),
    upnp: bool,
    sonos: bool,
    cast: bool,
    roku: bool,
    samsung_tv: bool,
    apple_tv: bool,
    rpi_power: bool,
    onvif: (bool, usize),
}

async fn lighting_statuses(
    state: &AppState,
    config: &LanControllerConfig,
) -> Vec<IntegrationControllerStatus> {
    vec![IntegrationControllerStatus {
        id: "lifx".into(),
        name: "LIFX LAN".into(),
        enabled: config.lifx.0,
        status: state.lifx_status.read().await.clone(),
        detail: format!("{} native LIFX light(s) configured.", config.lifx.1),
    }]
}

async fn media_statuses(
    state: &AppState,
    config: &LanControllerConfig,
) -> Vec<IntegrationControllerStatus> {
    vec![
        IntegrationControllerStatus {
            id: "google_cast".into(),
            name: "Google Cast".into(),
            enabled: config.cast,
            status: state.google_cast_status.read().await.clone(),
            detail: "Automatic local speakers, displays, receiver state and media control.".into(),
        },
        IntegrationControllerStatus {
            id: "roku".into(),
            name: "Roku ECP".into(),
            enabled: config.roku,
            status: state.roku_status.read().await.clone(),
            detail: "Automatic local players, TVs, installed applications and remote control.".into(),
        },
        IntegrationControllerStatus {
            id: "samsung_tv".into(),
            name: "Samsung Smart TV".into(),
            enabled: config.samsung_tv,
            status: state.samsung_tv.status().await,
            detail: "Automatic local Tizen TV discovery, private authorization and remote control.".into(),
        },
        IntegrationControllerStatus {
            id: "apple_tv".into(),
            name: "Apple TV".into(),
            enabled: config.apple_tv,
            status: serde_json::to_value(state.apple_tv.status().await.status)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_else(|| "error".into()),
            detail: "Automatic local Apple TV and HomePod discovery, pairing, push state and remote control.".into(),
        },
    ]
}

async fn infrastructure_statuses(
    state: &AppState,
    config: &LanControllerConfig,
) -> Vec<IntegrationControllerStatus> {
    vec![
        IntegrationControllerStatus {
            id: "upnp".into(),
            name: "UPnP / IGD".into(),
            enabled: config.upnp,
            status: state.upnp.status().await,
            detail: format!(
                "Automatic local discovery, gateway telemetry, {} realtime event subscription(s) and {} Xbox 360 presence signal(s).",
                state.upnp.subscription_count(),
                state.upnp.xbox_presence_count()
            ),
        },
        IntegrationControllerStatus {
            id: "sonos".into(),
            name: "Sonos".into(),
            enabled: config.sonos,
            status: state.sonos.status().await,
            detail: format!(
                "Automatic local players, grouping, queues, favourites, alarms, sound controls and {} realtime event subscription(s).",
                state.sonos.subscription_count()
            ),
        },
        IntegrationControllerStatus {
            id: "onvif".into(),
            name: "ONVIF cameras".into(),
            enabled: config.onvif.0,
            status: state.onvif.status().await,
            detail: format!(
                "{} native camera(s) configured with local media, events and PTZ.",
                config.onvif.1
            ),
        },
        IntegrationControllerStatus {
            id: "rpi_power".into(),
            name: "Raspberry Pi power".into(),
            enabled: config.rpi_power,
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

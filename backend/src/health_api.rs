use crate::AppState;
use axum::{Json, extract::State};
use chrono::Utc;
use serde::Serialize;

pub(crate) async fn health(State(state): State<AppState>) -> Json<serde_json::Value> {
    let (local_config, weather_config, google_tts_enabled, brrr_enabled) = {
        let config = state.config.load();
        (
            config.local_sensors.clone(),
            config.weather.clone(),
            config.google_translate.enabled,
            config.notifications.brrr.enabled,
        )
    };
    let local_status = state.local_sensors_status.read().await.clone();
    let thread = state.thread.status().await;
    let apple_tv = state.apple_tv.status().await;
    let homekit = state.homekit.status().await;
    let zwave = state.zwave.status().await;
    let (moon_status, sun_status) = {
        let astronomy = state.astronomy.read().await;
        (astronomy.moon_status.clone(), astronomy.sun_status.clone())
    };
    let weather_status = state.weather_status.read().await.clone();
    let mut integrations = primary_integration_statuses(&state, google_tts_enabled).await;
    let integration_tail = serde_json::json!({
            "moon": moon_status,
            "sun": sun_status,
            "uptime": local_status_for(local_config.enabled && local_config.uptime, &local_status),
            "local_ip": local_status_for(local_config.enabled && local_config.local_ip, &local_status),
            "cpuspeed": local_status_for(local_config.enabled && local_config.cpu_speed, &local_status),
            "season": local_status_for(local_config.enabled && local_config.season, &local_status),
            "version": local_status_for(local_config.enabled && local_config.version, &local_status),
            "worldclock": local_status_for(local_config.enabled && !local_config.worldclocks.is_empty(), &local_status),
            "services": state.service_monitor_status.read().await.clone(),
            "gdacs": state.gdacs_status.read().await.clone(),
            "github": state.github_status.read().await.clone(),
            "smartthings": state.smartthings_status.read().await.clone(),
            "switchbot": state.switchbot_status.read().await.clone(),
            "tahoma": state.tahoma_status.read().await.clone(),
            "flo": state.flo_status.read().await.clone(),
            "doorbird": state.doorbird_status.read().await.clone(),
            "tuya": state.tuya_status.read().await.clone(),
            "smart_life": state.smart_life_status.read().await.clone(),
            "tp_link": state.tp_link_status.read().await.clone(),
            "reolink": state.reolink_status.read().await.clone(),
            "roborock": state.roborock_status.read().await.clone(),
            "tfl": state.tfl_status.read().await.clone(),
            "usgs_earthquakes": state.usgs_earthquakes_status.read().await.clone(),
            "jellyfin": state.jellyfin_status.read().await.clone(),
            "weather": weather_status,
            "open_meteo": provider_status_for(&weather_config.provider, "open_meteo", &weather_status),
            "met_no": provider_status_for(&weather_config.provider, "met_no", &weather_status),
            "ping": state.ping_status.read().await.clone(),
            "wake_on_lan": state.wake_on_lan_status.read().await.clone(),
            "system_monitor": state.system_monitor_status.read().await.clone(),
            "zigbee": state.zigbee.integration_status().await,
            "matter": state.matter.health_state().await,
            "thread": serialized_state(thread.state),
            "apple_tv": serialized_state(apple_tv.status),
            "homekit": serialized_state(homekit.state),
            "zwave": serialized_state(zwave.state),
            "bluetooth": state.bluetooth_status.read().await.clone(),
            "brrr": if brrr_enabled { "configured" } else { "disabled" },
    });
    if let (Some(integrations), Some(tail)) =
        (integrations.as_object_mut(), integration_tail.as_object())
    {
        integrations.extend(tail.clone());
    }
    Json(serde_json::json!({
        "status": "ok",
        "database": if state.pool.is_some() { "connected" } else { "degraded" },
        "uptime_seconds": (Utc::now() - state.started_at).num_seconds().max(0),
        "integrations": integrations,
    }))
}

async fn primary_integration_statuses(
    state: &AppState,
    google_tts_enabled: bool,
) -> serde_json::Value {
    serde_json::json!({
        "mqtt": state.mqtt_status.read().await.clone(),
        "unifi": state.unifi_status.read().await.clone(),
        "protect": state.protect_status.read().await.clone(),
        "generic_camera": state.generic_camera_status.read().await.clone(),
        "google_cast": state.google_cast_status.read().await.clone(),
        "google_translate": if google_tts_enabled { "configured" } else { "disabled" },
        "rest": state.rest_status.read().await.clone(),
        "snmp": state.snmp_status.read().await.clone(),
        "shelly": state.shelly_status.read().await.clone(),
        "tasmota": state.tasmota_status.read().await.clone(),
        "esphome": state.esphome_status.read().await.clone(),
        "wled": state.wled_status.read().await.clone(),
        "hue": state.hue_status.read().await.clone(),
        "ipp": state.ipp_status.read().await.clone(),
        "rpi_power": state.rpi_power_status.read().await.clone(),
        "roku": state.roku_status.read().await.clone(),
        "psn": state.psn_status.read().await.clone(),
        "samsung_tv": state.samsung_tv.status().await,
        "wiz": state.wiz_status.read().await.clone(),
        "lifx": state.lifx_status.read().await.clone(),
        "upnp": state.upnp.status().await,
        "sonos": state.sonos.status().await,
        "nut": state.nut_status.read().await.clone(),
        "onvif": state.onvif.status().await,
    })
}

fn local_status_for(enabled: bool, status: &str) -> &str {
    if enabled { status } else { "disabled" }
}

fn provider_status_for<'a>(selected: &str, provider: &str, status: &'a str) -> &'a str {
    if selected == provider {
        status
    } else {
        "disabled"
    }
}

fn serialized_state<T: Serialize>(state: T) -> String {
    serde_json::to_value(state)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "error".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_local_sensor_reports_disabled_instead_of_shared_runtime_status() {
        assert_eq!(local_status_for(false, "connected"), "disabled");
        assert_eq!(local_status_for(true, "connected"), "connected");
    }

    #[test]
    fn only_the_selected_weather_provider_reports_runtime_status() {
        assert_eq!(
            provider_status_for("met_no", "met_no", "connected"),
            "connected"
        );
        assert_eq!(
            provider_status_for("met_no", "open_meteo", "connected"),
            "disabled"
        );
    }
}

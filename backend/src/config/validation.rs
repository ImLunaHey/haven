use std::path::Path;

use anyhow::{Context, Result};

use super::*;

pub(super) fn validate(config: &Config, path: &Path) -> Result<()> {
    validate_core(config, path)?;
    services::validate(&config.services, path)?;
    gdacs::validate(&config.gdacs, path)?;
    github::validate(&config.github, path)?;
    smartthings::validate(&config.smartthings, path)?;
    switchbot::validate(&config.switchbot, path)?;
    tahoma::validate(&config.tahoma, path)?;
    flo::validate(&config.flo, path)?;
    doorbird::validate(&config.doorbird, path)?;
    nuki::validate(&config.nuki, path)?;
    tuya_cloud::validate(&config.tuya, "tuya", path)?;
    tuya_cloud::validate(&config.smart_life, "smart_life", path)?;
    tp_link::validate(&config.tp_link, path)?;
    reolink::validate(&config.reolink, path)?;
    roborock::validate(&config.roborock, path)?;
    ring::validate(&config.ring, path)?;
    nest::validate(&config.nest, path)?;
    netatmo::validate(&config.netatmo, path)?;
    yalexs::validate(&config.august, "august", path)?;
    yalexs::validate(&config.yale, "yale", path)?;
    tfl::validate(&config.tfl, path)?;
    rail::validate(&config.rail, path)?;
    usgs_earthquakes::validate(&config.usgs_earthquakes, path)?;
    shelly::validate(&config.shelly, path)?;
    tasmota::validate(&config.tasmota, path)?;
    esphome::validate(&config.esphome, path)?;
    energy::validate(&config.energy, path)?;
    wled::validate(&config.wled, path)?;
    hue::validate(&config.hue, path)?;
    wiz::validate(&config.wiz, path)?;
    lifx::validate(&config.lifx, path)?;
    google_cast::validate(&config.google_cast, path)?;
    google_translate::validate(&config.google_translate, path)?;
    ipp::validate(&config.ipp, path)?;
    upnp::validate(&config.upnp, path)?;
    onvif::validate(&config.onvif, path)?;
    sonos::validate(&config.sonos, path)?;
    validate_legacy_services(config, path)?;
    household::validate(&config.household, path)?;
    zigbee::validate(&config.zigbee, path)?;
    matter::validate(&config.matter, path)?;
    thread::validate(&config.thread, path)?;
    homekit::validate(&config.homekit, path)?;
    zwave::validate(&config.zwave, path)?;
    anyhow::ensure!(
        config.devices.availability_timeout_seconds >= 10,
        "{}: devices.availability_timeout_seconds must be at least 10",
        path.display()
    );
    weather::validate(&config.weather, path)?;
    ping::validate(&config.ping, path)?;
    psn::validate(&config.psn, path)?;
    wake_on_lan::validate(&config.wake_on_lan, path)?;
    system_monitor::validate(&config.system_monitor, path)?;
    generic_camera::validate(&config.generic_camera, path)?;
    rest::validate(&config.rest, path)?;
    snmp::validate(&config.snmp, path)?;
    rpi_power::validate(&config.rpi_power, path)?;
    roku::validate(&config.roku, path)?;
    samsung_tv::validate(&config.samsung_tv, path)?;
    apple_tv::validate(&config.apple_tv, path)?;
    nut::validate(&config.nut, path)?;
    moon::validate(&config.moon, path)?;
    local_sensors::validate(&config.local_sensors, path)?;
    for schedule in &config.schedules {
        anyhow::ensure!(
            !schedule.id.trim().is_empty(),
            "schedule id cannot be empty"
        );
        anyhow::ensure!(
            !schedule.scene.trim().is_empty(),
            "schedule scene cannot be empty"
        );
        chrono::NaiveTime::parse_from_str(&schedule.time, "%H:%M")
            .with_context(|| format!("schedule {} has invalid time", schedule.id))?;
    }
    bluetooth::validate(&config.bluetooth, path)
}

fn validate_core(config: &Config, path: &Path) -> Result<()> {
    authentication::validate(&config.auth, path)?;
    bosch_shc::validate(&config.bosch_shc, path)?;
    notifications::validate(&config.notifications, path)
}

fn validate_legacy_services(config: &Config, path: &Path) -> Result<()> {
    if config.adapters.enabled {
        anyhow::ensure!(
            !config.adapters.tokens.is_empty()
                && config.adapters.tokens.iter().all(|token| token.len() >= 24),
            "{}: enabled adapters require at least one token of 24 or more characters",
            path.display()
        );
    }
    unifi::validate(&config.unifi, path)?;
    if config.jellyfin.enabled {
        anyhow::ensure!(
            config.jellyfin.base_url.starts_with("https://")
                || config.jellyfin.base_url.starts_with("http://"),
            "{}: jellyfin.base_url must be an http or https URL",
            path.display()
        );
        anyhow::ensure!(
            !config.jellyfin.api_key.trim().is_empty(),
            "{}: enabled Jellyfin requires an API key",
            path.display()
        );
        anyhow::ensure!(
            (5..=3_600).contains(&config.jellyfin.poll_seconds),
            "{}: jellyfin.poll_seconds must be between 5 and 3600",
            path.display()
        );
    }
    Ok(())
}

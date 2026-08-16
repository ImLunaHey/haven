use crate::{
    AppState, apple_tv,
    automation_recovery::resume_pending_automations,
    automation_transition_runtime::{StateTransition, automation_engine},
    availability_runtime::availability_monitor,
    bluetooth_runtime::{bluetooth_gatt_supervisor, bluetooth_scanner},
    checkpoint_runtime::checkpoint_platform,
    config_runtime::config_watcher,
    energy::energy_sampler,
    esphome_runtime::esphome_adapter,
    gdacs_runtime::gdacs_adapter,
    generic_camera_runtime::generic_camera_adapter,
    github_runtime::github_adapter,
    google_cast_runtime::google_cast_adapter,
    helper_runtime::helper_clock_engine,
    homekit::{self, HomeKitRuntimeEvent},
    household_runtime::context_engine,
    hue_runtime::hue_adapter,
    integration_ingest::{
        homekit_observation_engine, matter_observation_engine, zigbee_observation_engine,
        zwave_observation_engine,
    },
    ipp_runtime::ipp_adapter,
    jellyfin_runtime::jellyfin_adapter,
    lifx_runtime::lifx_adapter,
    local_sensors_runtime::local_sensors_adapter,
    matter::{self, MatterRuntimeEvent},
    mqtt_runtime::mqtt_adapter,
    nest_runtime::nest_adapter,
    netatmo_runtime::netatmo_adapter,
    network_probe_runtime::{ping_adapter, wake_on_lan_adapter},
    nuki_runtime::nuki_adapter,
    nut_runtime::nut_adapter,
    onvif_runtime::onvif_adapter,
    rail_runtime::rail_adapter,
    recording_continuity,
    reolink_runtime::reolink_adapter,
    rest_runtime::rest_adapter,
    ring_runtime::ring_adapter,
    roborock_runtime::roborock_adapter,
    roku_runtime::roku_adapter,
    rpi_power_runtime::rpi_power_adapter,
    samsung_tv_runtime::samsung_tv_adapter,
    schedule_runtime::schedule_engine,
    service_monitor_runtime::service_monitor_adapter,
    shelly_runtime::shelly_adapter,
    smartthings_runtime::smartthings_adapter,
    snmp_runtime::snmp_adapter,
    sonos_runtime::sonos_adapter,
    state_engine::{ControllerCommand, controller_command_engine},
    sun_runtime::sun_adapter,
    system_monitor_runtime::system_monitor_adapter,
    tasmota_runtime::tasmota_adapter,
    tfl_runtime::tfl_adapter,
    thread,
    tp_link_runtime::tp_link_adapter,
    tuya_cloud_runtime::{smart_life_adapter, tuya_adapter},
    unifi_runtime::unifi_adapter,
    upnp_runtime::upnp_adapter,
    usgs_earthquakes_runtime::usgs_earthquakes_adapter,
    virtual_runtime::virtual_device_engine,
    weather_runtime::{moon_adapter, weather_adapter},
    wiz_runtime::wiz_adapter,
    wled_runtime::wled_adapter,
    xbox_360_runtime::xbox_360_adapter,
    yalexs_runtime::{august_adapter, yale_adapter},
    zigbee::{self, RuntimeEvent as ZigbeeRuntimeEvent},
    zwave::{self, ZWaveRuntimeEvent},
};
use std::path::PathBuf;
use tokio::sync::mpsc;

mod psn;

pub(crate) struct RuntimeReceivers {
    pub(crate) automation: mpsc::UnboundedReceiver<StateTransition>,
    pub(crate) controller: mpsc::UnboundedReceiver<ControllerCommand>,
    pub(crate) zigbee_sender: mpsc::UnboundedSender<ZigbeeRuntimeEvent>,
    pub(crate) zigbee: mpsc::UnboundedReceiver<ZigbeeRuntimeEvent>,
    pub(crate) matter: mpsc::UnboundedReceiver<MatterRuntimeEvent>,
    pub(crate) homekit: mpsc::UnboundedReceiver<HomeKitRuntimeEvent>,
    pub(crate) zwave: mpsc::UnboundedReceiver<ZWaveRuntimeEvent>,
    pub(crate) apple_tv: mpsc::UnboundedReceiver<apple_tv::ControllerRequest>,
}

pub(crate) fn spawn_runtime_tasks(
    state: AppState,
    config_path: Option<PathBuf>,
    receivers: RuntimeReceivers,
) {
    let RuntimeReceivers {
        automation,
        controller,
        zigbee_sender,
        zigbee,
        matter,
        homekit,
        zwave,
        apple_tv,
    } = receivers;
    spawn_core_tasks(&state, config_path, automation, controller);
    spawn_protocol_tasks(
        &state,
        zigbee_sender,
        zigbee,
        matter,
        homekit,
        zwave,
        apple_tv,
    );
    spawn_integration_tasks(&state);
}

fn spawn_core_tasks(
    state: &AppState,
    config_path: Option<PathBuf>,
    automation: mpsc::UnboundedReceiver<StateTransition>,
    controller: mpsc::UnboundedReceiver<ControllerCommand>,
) {
    tokio::spawn(virtual_device_engine(state.clone()));
    tokio::spawn(helper_clock_engine(state.clone()));
    tokio::spawn(automation_engine(state.clone(), automation));
    tokio::spawn(controller_command_engine(state.clone(), controller));
    if let Some(path) = config_path {
        tokio::spawn(config_watcher(state.clone(), path));
    }
    tokio::spawn(checkpoint_platform(state.clone()));
    tokio::spawn(context_engine(state.clone()));
    tokio::spawn(schedule_engine(state.clone()));
    tokio::spawn(availability_monitor(state.clone()));
    tokio::spawn(recording_continuity::monitor(state.clone()));
    tokio::spawn(energy_sampler(state.clone()));
    tokio::spawn(resume_pending_automations(state.clone()));
}

fn spawn_protocol_tasks(
    state: &AppState,
    zigbee_sender: mpsc::UnboundedSender<ZigbeeRuntimeEvent>,
    zigbee: mpsc::UnboundedReceiver<ZigbeeRuntimeEvent>,
    matter: mpsc::UnboundedReceiver<MatterRuntimeEvent>,
    homekit: mpsc::UnboundedReceiver<HomeKitRuntimeEvent>,
    zwave: mpsc::UnboundedReceiver<ZWaveRuntimeEvent>,
    apple_tv_requests: mpsc::UnboundedReceiver<apple_tv::ControllerRequest>,
) {
    tokio::spawn(bluetooth_scanner(state.clone()));
    tokio::spawn(bluetooth_gatt_supervisor(state.clone()));
    tokio::spawn(zigbee::supervise(
        state.zigbee.clone(),
        state.config.clone(),
        state.discoveries.clone(),
        zigbee_sender,
    ));
    tokio::spawn(matter::supervise(
        state.matter.clone(),
        state.config.clone(),
    ));
    tokio::spawn(thread::supervise(
        state.thread.clone(),
        state.config.clone(),
    ));
    tokio::spawn(homekit::supervise(
        state.homekit.clone(),
        state.config.clone(),
    ));
    tokio::spawn(zwave::supervise(state.zwave.clone(), state.config.clone()));
    tokio::spawn(apple_tv::supervise(
        state.clone(),
        state.apple_tv.clone(),
        state.config.clone(),
        apple_tv_requests,
    ));
    tokio::spawn(zigbee_observation_engine(state.clone(), zigbee));
    tokio::spawn(matter_observation_engine(state.clone(), matter));
    tokio::spawn(homekit_observation_engine(state.clone(), homekit));
    tokio::spawn(zwave_observation_engine(state.clone(), zwave));
}

fn spawn_integration_tasks(state: &AppState) {
    tokio::spawn(mqtt_adapter(state.clone()));
    tokio::spawn(unifi_adapter(state.clone()));
    tokio::spawn(generic_camera_adapter(state.clone()));
    tokio::spawn(gdacs_adapter(state.clone()));
    tokio::spawn(github_adapter(state.clone()));
    tokio::spawn(smartthings_adapter(state.clone()));
    tokio::spawn(crate::switchbot_runtime::switchbot_adapter(state.clone()));
    tokio::spawn(crate::tahoma_runtime::tahoma_adapter(state.clone()));
    tokio::spawn(crate::flo_runtime::flo_adapter(state.clone()));
    tokio::spawn(crate::doorbird_runtime::doorbird_adapter(state.clone()));
    tokio::spawn(tuya_adapter(state.clone()));
    tokio::spawn(smart_life_adapter(state.clone()));
    tokio::spawn(tp_link_adapter(state.clone()));
    tokio::spawn(reolink_adapter(state.clone()));
    tokio::spawn(roborock_adapter(state.clone()));
    tokio::spawn(ring_adapter(state.clone()));
    tokio::spawn(nest_adapter(state.clone()));
    tokio::spawn(netatmo_adapter(state.clone()));
    tokio::spawn(nuki_adapter(state.clone()));
    tokio::spawn(crate::bosch_shc_runtime::adapter(state.clone()));
    tokio::spawn(august_adapter(state.clone()));
    tokio::spawn(yale_adapter(state.clone()));
    tokio::spawn(tfl_adapter(state.clone()));
    tokio::spawn(rail_adapter(state.clone()));
    tokio::spawn(google_cast_adapter(state.clone()));
    tokio::spawn(rest_adapter(state.clone()));
    tokio::spawn(snmp_adapter(state.clone()));
    tokio::spawn(nut_adapter(state.clone()));
    tokio::spawn(moon_adapter(state.clone()));
    tokio::spawn(jellyfin_adapter(state.clone()));
    tokio::spawn(weather_adapter(state.clone()));
    tokio::spawn(ping_adapter(state.clone()));
    tokio::spawn(wake_on_lan_adapter(state.clone()));
    tokio::spawn(system_monitor_adapter(state.clone()));
    tokio::spawn(sun_adapter(state.clone()));
    tokio::spawn(local_sensors_adapter(state.clone()));
    tokio::spawn(service_monitor_adapter(state.clone()));
    tokio::spawn(shelly_adapter(state.clone()));
    tokio::spawn(tasmota_adapter(state.clone()));
    tokio::spawn(esphome_adapter(state.clone()));
    tokio::spawn(wled_adapter(state.clone()));
    tokio::spawn(hue_adapter(state.clone()));
    tokio::spawn(ipp_adapter(state.clone()));
    tokio::spawn(rpi_power_adapter(state.clone()));
    tokio::spawn(roku_adapter(state.clone()));
    tokio::spawn(psn::adapter(state.clone()));
    tokio::spawn(samsung_tv_adapter(state.clone()));
    tokio::spawn(wiz_adapter(state.clone()));
    tokio::spawn(lifx_adapter(state.clone()));
    tokio::spawn(upnp_adapter(state.clone()));
    tokio::spawn(xbox_360_adapter(state.clone()));
    tokio::spawn(sonos_adapter(state.clone()));
    tokio::spawn(onvif_adapter(state.clone()));
    tokio::spawn(usgs_earthquakes_adapter(state.clone()));
}

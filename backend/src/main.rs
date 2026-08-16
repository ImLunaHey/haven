mod access_policy;
mod activity_runtime;
mod adapter_api;
mod api;
mod api_models;
mod api_routes;
mod app_state;
mod apple_tv;
mod apple_tv_api;
mod auth_api;
mod automation_actions;
mod automation_api;
mod automation_catalog;
mod automation_conditions;
mod automation_recovery;
mod automation_runs;
mod automation_runtime;
mod automation_transition_runtime;
mod automation_trigger_policy;
mod availability_runtime;
mod backup_api;
mod backup_validation;
mod bluetooth_runtime;
mod bootstrap;
mod bosch_shc_api;
mod bosch_shc_runtime;
mod camera_api;
mod camera_automation_runtime;
mod camera_event_runtime;
mod checkpoint_runtime;
mod config;
mod config_runtime;
mod controller_api;
mod controller_status_bosch_shc;
mod controller_status_doorbird;
mod controller_status_flo;
mod controller_status_gdacs;
mod controller_status_github;
mod controller_status_lan;
mod controller_status_nest;
mod controller_status_netatmo;
mod controller_status_nuki;
mod controller_status_reolink;
mod controller_status_ring;
mod controller_status_roborock;
mod controller_status_smartthings;
mod controller_status_switchbot;
mod controller_status_tahoma;
mod controller_status_thread;
mod controller_status_tp_link;
mod controller_status_tuya_cloud;
mod controller_status_usgs_earthquakes;
mod controller_status_yalexs;
mod core_api;
mod device_api;
mod device_command;
mod device_insights;
mod device_mutation_api;
mod dlna_api;
mod dlna_models;
mod domain;
mod doorbird_runtime;
mod energy;
mod energy_settings_api;
mod esphome_connection;
mod esphome_runtime;
mod flo_runtime;
mod gdacs_runtime;
mod generic_camera_runtime;
mod github_runtime;
mod google_cast_runtime;
mod health_api;
mod helper_runtime;
mod helpers;
mod history;
mod homekit;
mod household_api;
mod household_automation_runtime;
mod household_presence;
mod household_runtime;
mod hue_runtime;
mod integration_discovery_api;
mod integration_ingest;
mod integration_recipes;
mod integration_settings_api;
mod integration_settings_apple_tv;
mod integration_settings_apply;
mod integration_settings_apply_devices;
mod integration_settings_bosch_shc;
mod integration_settings_domain;
mod integration_settings_doorbird;
mod integration_settings_flo;
mod integration_settings_gdacs;
mod integration_settings_github;
mod integration_settings_google_cast;
mod integration_settings_hue;
mod integration_settings_ipp;
mod integration_settings_lan;
mod integration_settings_lifx;
mod integration_settings_matter;
mod integration_settings_models;
mod integration_settings_nest;
mod integration_settings_netatmo;
mod integration_settings_nuki;
mod integration_settings_onvif;
mod integration_settings_rail;
mod integration_settings_reolink;
mod integration_settings_ring;
mod integration_settings_roborock;
mod integration_settings_roku;
mod integration_settings_rpi_power;
mod integration_settings_samsung_tv;
mod integration_settings_smartthings;
mod integration_settings_snapshot;
mod integration_settings_snmp;
mod integration_settings_sonos;
mod integration_settings_switchbot;
mod integration_settings_tahoma;
mod integration_settings_tfl;
mod integration_settings_thread;
mod integration_settings_tp_link;
mod integration_settings_tuya_cloud;
mod integration_settings_upnp;
mod integration_settings_usgs_earthquakes;
mod integration_settings_wiz;
mod integration_settings_yalexs;
pub mod integrations;
mod ipp_runtime;
mod jellyfin_runtime;
mod lifx_runtime;
mod local_sensors_runtime;
mod matter;
mod media_api;
mod mqtt_runtime;
mod nest_media_api;
mod nest_oauth_api;
mod nest_runtime;
mod netatmo_oauth_api;
mod netatmo_runtime;
mod netatmo_webhook_api;
mod network_probe_runtime;
mod notification_destinations_api;
mod notification_policy;
mod notification_policy_api;
mod notification_runtime;
mod nuki_callback_api;
mod nuki_runtime;
mod nut_runtime;
mod onvif_api;
mod onvif_models;
mod onvif_presenter;
mod onvif_runtime;
mod onvif_state;
mod radio_api;
mod radio_models;
mod rail_runtime;
mod realtime_api;
mod recording_continuity;
mod reolink_api;
mod reolink_models;
mod reolink_runtime;
mod rest_runtime;
mod ring_media_api;
mod ring_runtime;
mod roborock_runtime;
mod roku_runtime;
mod rpi_power_runtime;
mod runtime_tasks;
mod samsung_tv_api;
mod samsung_tv_runtime;
mod scene_api;
mod scene_engine;
mod schedule_runtime;
mod seed;
mod service_monitor_runtime;
mod shelly_runtime;
mod smartthings_runtime;
mod snmp_runtime;
mod sonos_api;
mod sonos_models;
mod sonos_runtime;
mod sonos_state;
mod state;
mod state_engine;
mod storage;
mod structure_api;
mod sun_api;
mod sun_models;
mod sun_runtime;
mod switchbot_runtime;
mod system_monitor_runtime;
mod tahoma_runtime;
mod tasmota_runtime;
mod tfl_runtime;
mod thread;
mod thread_api;
mod tp_link_runtime;
mod tts_api;
mod tts_models;
mod tts_service;
mod tuya_cloud_runtime;
mod unifi_client;
mod unifi_runtime;
mod unifi_snapshot;
mod upnp_event_api;
mod upnp_event_runtime;
mod upnp_igd_api;
mod upnp_igd_models;
mod upnp_runtime;
mod upnp_state;
mod usgs_earthquakes_runtime;
mod virtual_runtime;
mod weather_runtime;
mod wiz_runtime;
mod wled_runtime;
mod world_api;
mod world_models;
mod xbox_360_runtime;
mod yalexs_oauth_api;
mod yalexs_runtime;
mod zigbee;
mod zwave;
pub(crate) use api_models::*;
use app_state::{AppServices, AppState, MqttPublisher};
use automation_api::validate_automation;
use automation_catalog::automation_from_input;
use automation_conditions::conditions_match;
use axum::{
    Json,
    body::{Body, to_bytes},
    extract::{Path, Query, Request, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use bluetooth_runtime::{
    bluetooth_gatt_command_key, encode_bluetooth_gatt_value, record_discovery,
};
use btleplug::api::{CharPropFlags, Peripheral as _, WriteType};
use chrono::{Duration, NaiveTime, Utc};
use config::Config;
use device_command::{command, dispatch_capability_command};
use device_insights::{
    build_device_diagnostics, device_integration_status, load_device_timeline,
    related_automation_ids, related_scene_ids,
};
use domain::*;
use integration_ingest::ingest_observations;
pub(crate) use integration_settings_domain::*;
pub(crate) use integration_settings_google_cast::*;
pub(crate) use integration_settings_ipp::*;
pub(crate) use integration_settings_lifx::*;
pub(crate) use integration_settings_matter::*;
pub(crate) use integration_settings_models::*;
pub(crate) use integration_settings_onvif::*;
pub(crate) use integration_settings_roku::*;
pub(crate) use integration_settings_rpi_power::*;
pub(crate) use integration_settings_sonos::*;
pub(crate) use integration_settings_thread::*;
pub(crate) use integration_settings_upnp::*;
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use runtime_tasks::{RuntimeReceivers, spawn_runtime_tasks};
use scene_engine::{activate_scene, valid_restore_key};
use state::reconcile_device_observations;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, atomic::Ordering},
};
use structure_api::valid_structure_name;
use tokio::sync::{Mutex, broadcast, mpsc};
use uuid::Uuid;
pub(crate) use world_models::*;
pub(crate) use {
    dlna_models::*, radio_models::*, sonos_models::*, sun_models::*, tts_models::*,
    upnp_igd_models::*,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let Some(bootstrap) = bootstrap::initialize().await? else {
        return Ok(());
    };
    let config_path = bootstrap.config_path.clone();
    let (tx, _) = broadcast::channel(256);
    let zigbee = zigbee::ZigbeeService::new(&bootstrap.config.zigbee, tx.clone());
    let (automation_tx, automation_rx) = mpsc::unbounded_channel();
    let (controller_tx, controller_rx) = mpsc::unbounded_channel();
    let (zigbee_observation_tx, zigbee_observation_rx) = mpsc::unbounded_channel();
    let (matter_observation_tx, matter_observation_rx) = mpsc::unbounded_channel();
    let matter = matter::MatterService::new(&bootstrap.config.matter, matter_observation_tx);
    let thread = thread::ThreadService::new(&bootstrap.config.thread, tx.clone());
    let (apple_tv, apple_tv_requests) =
        apple_tv::AppleTvService::new(&bootstrap.config.apple_tv, tx.clone());
    let (homekit_observation_tx, homekit_observation_rx) = mpsc::unbounded_channel();
    let homekit = homekit::HomeKitService::new(&bootstrap.config.homekit, homekit_observation_tx);
    let (zwave_observation_tx, zwave_observation_rx) = mpsc::unbounded_channel();
    let zwave = zwave::ZWaveService::new(&bootstrap.config.zwave, zwave_observation_tx);
    let (adapter_tx, _) = broadcast::channel(256);
    let state = AppState::new(
        bootstrap,
        AppServices {
            realtime: tx,
            automation: automation_tx,
            controller: controller_tx,
            adapter: adapter_tx,
            zigbee,
            matter,
            thread,
            apple_tv,
            homekit,
            zwave,
        },
    );
    spawn_runtime_tasks(
        state.clone(),
        config_path,
        RuntimeReceivers {
            automation: automation_rx,
            controller: controller_rx,
            zigbee_sender: zigbee_observation_tx,
            zigbee: zigbee_observation_rx,
            matter: matter_observation_rx,
            homekit: homekit_observation_rx,
            zwave: zwave_observation_rx,
            apple_tv: apple_tv_requests,
        },
    );
    let app = api::router(state.clone());
    let bind = state.config.load().server.bind.clone();
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!(%bind,"Haven backend ready");
    axum::serve(listener, app).await?;
    Ok(())
}

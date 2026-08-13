use crate::{
    AppState,
    backup_api::{export_backup, restore_backup},
    core_api::{energy, energy_forecast, home, network},
    energy::{self as energy_domain},
    energy_settings_api, history,
    realtime_api::realtime,
    sun_api::sun,
    upnp_igd_api::{create_mapping, gateways, remove_mapping},
    world_api::world,
};
use axum::{Router, routing::get};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/home", get(home))
        .route("/api/world", get(world))
        .route("/api/energy", get(energy))
        .route("/api/energy/forecast", get(energy_forecast))
        .route(
            "/api/energy/providers",
            get(energy_settings_api::providers_list),
        )
        .route("/api/energy/tariff", get(energy_settings_api::tariff))
        .route(
            "/api/energy/meters",
            get(energy_domain::meter_api::get).put(energy_domain::meter_api::update),
        )
        .route(
            "/api/energy/meters/{device_id}",
            get(energy_domain::meter_detail::get),
        )
        .route(
            "/api/energy/meters/{device_id}/setup",
            axum::routing::put(energy_domain::meter_api::setup),
        )
        .route(
            "/api/energy/settings",
            get(energy_settings_api::settings).put(energy_settings_api::update),
        )
        .route("/api/network", get(network))
        .route("/api/network/upnp-gateways", get(gateways))
        .route(
            "/api/network/upnp-gateways/{gateway_id}/port-mappings",
            axum::routing::post(create_mapping).delete(remove_mapping),
        )
        .route("/api/sun", get(sun))
        .route("/api/history", get(history::get_history))
        .route("/api/realtime", get(realtime))
        .route("/api/backups/export", get(export_backup))
        .route("/api/backups/restore", axum::routing::post(restore_backup))
}

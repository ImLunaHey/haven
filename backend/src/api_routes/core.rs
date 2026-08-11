use crate::{
    AppState,
    backup_api::{export_backup, restore_backup},
    core_api::{energy, home, network},
    history,
    realtime_api::realtime,
    sun_api::sun,
    upnp_igd_api::{create_mapping, gateways, remove_mapping},
};
use axum::{Router, routing::get};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/home", get(home))
        .route("/api/energy", get(energy))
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

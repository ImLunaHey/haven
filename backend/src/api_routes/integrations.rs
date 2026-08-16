use crate::{
    AppState, apple_tv_api::*, bosch_shc_api, controller_api::*, integration_settings_api::*,
    nest_oauth_api, netatmo_oauth_api, samsung_tv_api::*, thread_api::*, yalexs_oauth_api,
};
use axum::{
    Router,
    routing::{get, post},
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/integrations/controllers",
            get(integration_controllers),
        )
        .route(
            "/api/integrations/settings",
            get(integration_settings).put(update_integration_settings),
        )
        .route("/api/integrations/psn", get(psn_overview))
        .route("/api/integrations/hue/discover", get(discover_hue_bridges))
        .route("/api/integrations/hue/register", post(register_hue_bridge))
        .route(
            "/api/integrations/nuki/discover",
            get(discover_nuki_bridges),
        )
        .route(
            "/api/integrations/nuki/authorize",
            post(authorize_nuki_bridge),
        )
        .route(
            "/api/integrations/bosch-shc/discover",
            get(bosch_shc_api::discover),
        )
        .route(
            "/api/integrations/bosch-shc/pair",
            post(bosch_shc_api::pair),
        )
        .route(
            "/api/integrations/shelly/discover",
            get(discover_shelly_devices),
        )
        .route(
            "/api/integrations/tp-link/discover",
            get(discover_tp_link_devices),
        )
        .route(
            "/api/integrations/roborock/request-code",
            post(request_roborock_code),
        )
        .route(
            "/api/integrations/roborock/login",
            post(complete_roborock_login),
        )
        .route("/api/integrations/ring/login", post(complete_ring_login))
        .route(
            "/api/integrations/nest/oauth/start",
            post(nest_oauth_api::start),
        )
        .route(
            "/api/integrations/nest/oauth/callback",
            get(nest_oauth_api::callback),
        )
        .route(
            "/api/integrations/netatmo/oauth/start",
            post(netatmo_oauth_api::start),
        )
        .route(
            "/api/integrations/netatmo/oauth/callback",
            get(netatmo_oauth_api::callback),
        )
        .route(
            "/api/integrations/{brand}/oauth/start",
            post(yalexs_oauth_api::start),
        )
        .route(
            "/api/integrations/{brand}/oauth/callback",
            get(yalexs_oauth_api::callback),
        )
        .route(
            "/api/integrations/matter/commissioning",
            get(matter_commissioning_status).post(commission_matter_device),
        )
        .route(
            "/api/integrations/matter/discovery",
            get(discover_matter_devices),
        )
        .route("/api/integrations/thread", get(thread_status))
        .route("/api/integrations/apple-tv", get(apple_tv_status))
        .route(
            "/api/integrations/apple-tv/pair/start",
            post(start_apple_tv_pairing),
        )
        .route(
            "/api/integrations/apple-tv/pair/finish",
            post(finish_apple_tv_pairing),
        )
        .route("/api/integrations/apple-tv/forget", post(forget_apple_tv))
        .route("/api/integrations/samsung-tv", get(samsung_tv_devices))
        .route(
            "/api/integrations/samsung-tv/authorize",
            post(authorize_samsung_tv),
        )
        .route(
            "/api/integrations/samsung-tv/forget",
            post(forget_samsung_tv_authorization),
        )
        .route(
            "/api/integrations/homekit",
            get(homekit_status).post(discover_homekit),
        )
        .route("/api/integrations/homekit/pair", post(pair_homekit))
        .route(
            "/api/integrations/zwave",
            get(zwave_status).post(zwave_operation),
        )
        .route(
            "/api/integrations/zwave/backup",
            get(zwave_backup_status)
                .post(create_zwave_backup)
                .put(restore_zwave_backup),
        )
        .route(
            "/api/integrations/zwave/backup/export",
            get(export_zwave_backup),
        )
        .route(
            "/api/integrations/zigbee/commissioning",
            get(zigbee_commissioning_status)
                .post(start_zigbee_commissioning)
                .delete(stop_zigbee_commissioning),
        )
        .route(
            "/api/integrations/zigbee/diagnostics",
            get(zigbee_diagnostics),
        )
        .route(
            "/api/integrations/zigbee/network",
            post(create_zigbee_network),
        )
        .route(
            "/api/integrations/zigbee/backup",
            get(zigbee_backup_status).post(restore_zigbee_network),
        )
        .route(
            "/api/integrations/zigbee/backup/export",
            get(export_zigbee_backup),
        )
}

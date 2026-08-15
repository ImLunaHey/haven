use crate::{
    AppState,
    adapter_api::{adapter_commands, adapter_event, recipe_webhook},
    api_routes,
    auth_api::{auth_status, authorize_request},
    health_api::health,
    netatmo_webhook_api, nuki_callback_api,
    tts_api::tts_audio,
    upnp_event_api,
};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    middleware,
    routing::{any, get, post},
};
use tower_http::trace::TraceLayer;

pub(crate) fn router(state: AppState) -> Router {
    let upnp_events = Router::new()
        .route(
            "/api/integrations/upnp/events/{token}",
            any(upnp_event_api::notify),
        )
        .layer(DefaultBodyLimit::max(64 * 1024));
    let netatmo_events = Router::new()
        .route(
            "/api/integrations/netatmo/webhook/{secret}",
            post(netatmo_webhook_api::webhook),
        )
        .layer(DefaultBodyLimit::max(64 * 1024));
    let nuki_events = Router::new()
        .route(
            "/api/integrations/nuki/callback/{bridge_id}/{secret}",
            post(nuki_callback_api::callback),
        )
        .layer(DefaultBodyLimit::max(16 * 1024));
    let protected = Router::new()
        .merge(api_routes::core::routes())
        .merge(api_routes::cameras_media::routes())
        .merge(api_routes::devices::routes())
        .merge(api_routes::automations::routes())
        .merge(api_routes::household::routes())
        .merge(api_routes::integrations::routes())
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            authorize_request,
        ));
    Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/status", get(auth_status))
        .merge(lucid_auth::axum::router(state.auth.clone()))
        .route("/api/media/tts/audio/{id}", get(tts_audio))
        .route("/api/integrations/events", post(adapter_event))
        .route(
            "/api/integrations/recipes/{id}/events",
            post(recipe_webhook),
        )
        .route("/api/integrations/commands", get(adapter_commands))
        .merge(upnp_events)
        .merge(netatmo_events)
        .merge(nuki_events)
        .merge(protected)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

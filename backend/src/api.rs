use crate::{
    AppState,
    adapter_api::{adapter_commands, adapter_event, recipe_webhook},
    api_routes,
    auth_api::{auth_status, authorize_request, login, logout},
    health_api::health,
    tts_api::tts_audio,
};
use axum::{
    Router, middleware,
    routing::{get, post},
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

pub(crate) fn router(state: AppState) -> Router {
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
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/media/tts/audio/{id}", get(tts_audio))
        .route("/api/integrations/events", post(adapter_event))
        .route(
            "/api/integrations/recipes/{id}/events",
            post(recipe_webhook),
        )
        .route("/api/integrations/commands", get(adapter_commands))
        .merge(protected)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

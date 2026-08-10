use crate::{
    AppState,
    automation_api::{
        automation_runs, automations, create_automation, delete_automation, update_automation,
    },
    automation_catalog::{automation_packs, install_automation_pack},
    automation_runtime::run_automation,
    scene_api::{create_scene, delete_scene, scenes, update_scene},
    scene_engine::activate_scene,
};
use axum::{
    Router,
    routing::{get, post, put},
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/scenes", get(scenes).post(create_scene))
        .route("/api/scenes/{id}", put(update_scene).delete(delete_scene))
        .route("/api/scenes/{id}/activate", post(activate_scene))
        .route("/api/automations", get(automations).post(create_automation))
        .route("/api/automation-packs", get(automation_packs))
        .route(
            "/api/automation-packs/{id}/install",
            post(install_automation_pack),
        )
        .route(
            "/api/automations/{id}",
            put(update_automation).delete(delete_automation),
        )
        .route("/api/automations/{id}/run", post(run_automation))
        .route("/api/automations/{id}/runs", get(automation_runs))
}

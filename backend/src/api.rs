use crate::{
    adapter_api::{adapter_commands, adapter_event, recipe_webhook},
    auth_api::{auth_status, authorize_request, export_backup, login, logout, restore_backup},
    automation_api::{
        automation_runs, automations, create_automation, delete_automation, update_automation,
    },
    automation_catalog::{
        automation_packs, device_automation_suggestions, install_automation_pack,
        install_device_automation_suggestion,
    },
    automation_runtime::run_automation,
    camera_api::{
        camera_event_clip, camera_event_thumbnail, camera_events, camera_snapshot, cameras,
        protect_diagnostics, update_camera_recording,
    },
    controller_api::*,
    device_api::{
        device, device_certification, device_certifications, device_detail, devices,
        run_device_certification,
    },
    device_command::command,
    device_mutation_api::{
        create_virtual_device, delete_virtual_device, update_device, virtual_device_templates,
    },
    household_api::{
        activity, calendar, context, conversation, create_calendar_event, create_todo,
        delete_calendar_event, delete_todo, notifications, read_notification, schedules, set_mode,
        todos, update_calendar_event, update_todo, weather,
    },
    integration_discovery_api::{claim_discovered_device, discovered_devices},
    media_api::{
        create_media_automation_preset, media, media_automation_readiness, media_item_image,
        media_library, media_session_command,
    },
    notification_runtime::{
        notification_delivery_settings, test_notification_delivery,
        update_notification_delivery_settings,
    },
    scene_api::{create_scene, delete_scene, scenes, update_scene},
    scene_engine::activate_scene,
    structure_api::{areas, create_area, delete_area, room, rooms, update_area, update_room},
    *,
};
use axum::{
    Router, middleware,
    routing::{get, post, put},
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

pub(crate) fn router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/api/home", get(home))
        .route("/api/energy", get(energy))
        .route("/api/network", get(network))
        .route("/api/cameras", get(cameras))
        .route(
            "/api/integrations/unifi-protect/diagnostics",
            get(protect_diagnostics),
        )
        .route("/api/cameras/{id}/snapshot", get(camera_snapshot))
        .route("/api/cameras/{id}/recording", put(update_camera_recording))
        .route("/api/camera-events", get(camera_events))
        .route(
            "/api/camera-events/{id}/thumbnail",
            get(camera_event_thumbnail),
        )
        .route("/api/camera-events/{id}/clip", get(camera_event_clip))
        .route("/api/media", get(media))
        .route("/api/media/library", get(media_library))
        .route(
            "/api/media/sessions/{id}/command",
            post(media_session_command),
        )
        .route("/api/media/items/{id}/image", get(media_item_image))
        .route(
            "/api/automations/presets/media/readiness",
            get(media_automation_readiness),
        )
        .route(
            "/api/automations/presets/media",
            post(create_media_automation_preset),
        )
        .route("/api/areas", get(areas).post(create_area))
        .route("/api/areas/{id}", put(update_area).delete(delete_area))
        .route("/api/rooms", get(rooms))
        .route("/api/rooms/{id}", get(room).put(update_room))
        .route("/api/devices", get(devices))
        .route("/api/devices/{id}", get(device))
        .route("/api/devices/{id}/details", get(device_detail))
        .route(
            "/api/devices/{id}/certification",
            get(device_certification).post(run_device_certification),
        )
        .route("/api/certifications", get(device_certifications))
        .route(
            "/api/devices/{id}/firmware",
            get(zigbee_ota_status)
                .post(start_zigbee_ota)
                .delete(cancel_zigbee_ota),
        )
        .route(
            "/api/devices/{id}/automation-suggestions",
            get(device_automation_suggestions),
        )
        .route(
            "/api/devices/{id}/automation-suggestions/{key}",
            post(install_device_automation_suggestion),
        )
        .route("/api/devices/{id}", put(update_device))
        .route("/api/devices/{id}/capabilities/{capability}", post(command))
        .route(
            "/api/virtual-devices/templates",
            get(virtual_device_templates),
        )
        .route("/api/virtual-devices", post(create_virtual_device))
        .route(
            "/api/virtual-devices/{id}",
            axum::routing::delete(delete_virtual_device),
        )
        .route("/api/history", get(history::get_history))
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
        .route("/api/notifications", get(notifications))
        .route("/api/notifications/test", post(test_notification_delivery))
        .route(
            "/api/notifications/delivery",
            get(notification_delivery_settings).put(update_notification_delivery_settings),
        )
        .route("/api/activity", get(activity))
        .route("/api/context", get(context))
        .route("/api/context/mode", post(set_mode))
        .route("/api/calendar", get(calendar).post(create_calendar_event))
        .route(
            "/api/calendar/{id}",
            put(update_calendar_event).delete(delete_calendar_event),
        )
        .route("/api/todos", get(todos).post(create_todo))
        .route("/api/todos/{id}", put(update_todo).delete(delete_todo))
        .route("/api/conversation", post(conversation))
        .route("/api/weather", get(weather))
        .route("/api/schedules", get(schedules))
        .route("/api/integrations/discovered", get(discovered_devices))
        .route(
            "/api/integrations/controllers",
            get(integration_controllers),
        )
        .route(
            "/api/integrations/settings",
            get(integration_settings).put(update_integration_settings),
        )
        .route(
            "/api/integrations/matter/commissioning",
            get(matter_commissioning_status).post(commission_matter_device),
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
        .route(
            "/api/integrations/discovered/claim",
            post(claim_discovered_device),
        )
        .route("/api/notifications/{id}/read", put(read_notification))
        .route("/api/realtime", get(realtime))
        .route("/api/backups/export", get(export_backup))
        .route("/api/backups/restore", post(restore_backup))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            authorize_request,
        ));
    Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/status", get(auth_status))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/integrations/events", post(adapter_event))
        .route(
            "/api/integrations/recipes/{id}/events",
            post(recipe_webhook),
        )
        .route("/api/integrations/commands", get(adapter_commands))
        .merge(protected)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone())
}

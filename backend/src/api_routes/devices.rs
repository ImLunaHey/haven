use crate::{
    AppState,
    automation_catalog::{device_automation_suggestions, install_device_automation_suggestion},
    controller_api::{cancel_zigbee_ota, start_zigbee_ota, zigbee_ota_status},
    device_api::{
        device, device_certification, device_certifications, device_detail, devices,
        run_device_certification,
    },
    device_command::command,
    device_mutation_api::{
        create_virtual_device, delete_virtual_device, update_device, update_device_control_policy,
        virtual_device_templates,
    },
    integration_discovery_api::{claim_discovered_device, discovered_devices},
    structure_api::{areas, create_area, delete_area, room, rooms, update_area, update_room},
};
use axum::{
    Router,
    routing::{get, post, put},
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/areas", get(areas).post(create_area))
        .route("/api/areas/{id}", put(update_area).delete(delete_area))
        .route("/api/rooms", get(rooms))
        .route("/api/rooms/{id}", get(room).put(update_room))
        .route("/api/devices", get(devices))
        .route("/api/devices/{id}", get(device).put(update_device))
        .route(
            "/api/devices/{id}/control-policy",
            put(update_device_control_policy),
        )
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
        .route("/api/devices/{id}/capabilities/{capability}", post(command))
        .route(
            "/api/devices/{id}/capabilities/{capability}/protected-command",
            post(crate::device_command::protected_command),
        )
        .route(
            "/api/virtual-devices/templates",
            get(virtual_device_templates),
        )
        .route("/api/virtual-devices", post(create_virtual_device))
        .route(
            "/api/virtual-devices/{id}",
            axum::routing::delete(delete_virtual_device),
        )
        .route("/api/integrations/discovered", get(discovered_devices))
        .route(
            "/api/integrations/discovered/claim",
            post(claim_discovered_device),
        )
}

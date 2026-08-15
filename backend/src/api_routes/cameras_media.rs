use crate::{
    AppState,
    camera_api::{
        camera_event_clip, camera_event_thumbnail, camera_events, camera_snapshot, camera_stream,
        cameras, doorbird_talkback, protect_diagnostics, update_camera_recording,
    },
    dlna_api::{dlna_browse, dlna_play, dlna_servers},
    media_api::{
        create_media_automation_preset, media, media_automation_readiness, media_item_image,
        media_library, media_session_command,
    },
    onvif_api,
    radio_api::{radio_facets, radio_playback, radio_stations},
    reolink_api, sonos_api,
    tts_api::{google_tts_info, synthesize_speech},
};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post, put},
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/cameras", get(cameras))
        .route("/api/integrations/onvif/discover", get(onvif_api::discover))
        .route(
            "/api/integrations/unifi-protect/diagnostics",
            get(protect_diagnostics),
        )
        .route("/api/cameras/{id}/snapshot", get(camera_snapshot))
        .route("/api/cameras/{id}/stream", get(camera_stream))
        .route(
            "/api/cameras/{id}/talkback",
            post(doorbird_talkback).layer(DefaultBodyLimit::max(80_000)),
        )
        .route("/api/cameras/{id}/recording", put(update_camera_recording))
        .route("/api/cameras/{id}/onvif", get(onvif_api::details))
        .route("/api/cameras/{id}/onvif/snapshot", get(onvif_api::snapshot))
        .route("/api/cameras/{id}/onvif/stream", get(onvif_api::stream))
        .route(
            "/api/cameras/{id}/onvif/recordings/{recording_id}/stream",
            get(onvif_api::recording_stream),
        )
        .route("/api/cameras/{id}/onvif/ptz", post(onvif_api::ptz))
        .route("/api/cameras/{id}/onvif/imaging", put(onvif_api::imaging))
        .route("/api/cameras/{id}/reolink", get(reolink_api::details))
        .route("/api/cameras/{id}/reolink/stream", get(reolink_api::stream))
        .route(
            "/api/cameras/{id}/reolink/recordings/{recording_id}",
            get(reolink_api::recording),
        )
        .route("/api/camera-events", get(camera_events))
        .route(
            "/api/camera-events/{id}/thumbnail",
            get(camera_event_thumbnail),
        )
        .route("/api/camera-events/{id}/clip", get(camera_event_clip))
        .route("/api/media", get(media))
        .route("/api/media/library", get(media_library))
        .route("/api/media/dlna/servers", get(dlna_servers))
        .route("/api/media/dlna/servers/{id}/browse", get(dlna_browse))
        .route("/api/media/dlna/play", post(dlna_play))
        .route("/api/media/sonos", get(sonos_api::overview))
        .route("/api/media/sonos/favorites", get(sonos_api::favorites))
        .route(
            "/api/media/sonos/favorites/{id}/artwork",
            get(sonos_api::favorite_artwork),
        )
        .route(
            "/api/media/sonos/favorites/{id}/play",
            post(sonos_api::play_favorite),
        )
        .route(
            "/api/media/sonos/groups/{id}/queue",
            get(sonos_api::queue).post(sonos_api::add_queue_item),
        )
        .route(
            "/api/media/sonos/groups/{id}/command",
            post(sonos_api::group_command),
        )
        .route(
            "/api/media/sonos/players/{id}/group",
            post(sonos_api::group_player),
        )
        .route("/api/media/sonos/alarms", post(sonos_api::create_alarm))
        .route(
            "/api/media/sonos/alarms/{id}",
            put(sonos_api::update_alarm)
                .patch(sonos_api::set_alarm_enabled)
                .delete(sonos_api::delete_alarm),
        )
        .route("/api/media/radio/stations", get(radio_stations))
        .route("/api/media/radio/facets", get(radio_facets))
        .route(
            "/api/media/tts",
            get(google_tts_info).post(synthesize_speech),
        )
        .route(
            "/api/media/radio/stations/{id}/playback",
            post(radio_playback),
        )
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
}

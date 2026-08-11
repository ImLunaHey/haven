use crate::{
    AppState,
    activity_runtime::record_activity,
    domain::RealtimeEvent,
    integrations::{generic_camera, onvif},
    onvif_models::{OnvifCameraCandidate, OnvifCameraDetails, OnvifImagingInput, OnvifPtzInput},
};

pub(crate) async fn discover() -> Result<Json<Vec<OnvifCameraCandidate>>, (StatusCode, String)> {
    let cameras = onvif::discover(3)
        .await
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    Ok(Json(
        cameras
            .into_iter()
            .filter_map(|camera| {
                let id = candidate_id(&camera.endpoint_reference)?;
                let name = camera
                    .scopes
                    .iter()
                    .find_map(|scope| scope.split("/name/").nth(1))
                    .map(|name| name.replace(['_', '+'], " "))
                    .filter(|name| !name.is_empty() && name.len() <= 100)
                    .unwrap_or_else(|| format!("Camera {id}"));
                Some(OnvifCameraCandidate {
                    id,
                    name,
                    device_service: camera.device_service.to_string(),
                })
            })
            .collect(),
    ))
}
use axum::{
    Json,
    body::Body,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::Response,
};

pub(crate) async fn details(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<OnvifCameraDetails>, StatusCode> {
    let camera = state.onvif.camera(&id).await.ok_or(StatusCode::NOT_FOUND)?;
    let event_connected = state.onvif.event_connected(&id).await;
    Ok(Json(crate::onvif_presenter::details(
        id,
        &camera,
        event_connected,
    )))
}

pub(crate) async fn ptz(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<OnvifPtzInput>,
) -> Result<StatusCode, (StatusCode, String)> {
    let camera = state
        .onvif
        .camera(&id)
        .await
        .ok_or_else(|| (StatusCode::NOT_FOUND, "ONVIF camera was not found".into()))?;
    let endpoint = camera.endpoints.ptz.as_ref().ok_or_else(|| {
        (
            StatusCode::METHOD_NOT_ALLOWED,
            "Camera does not expose PTZ control".into(),
        )
    })?;
    let command = ptz_command(&camera, input)?;
    onvif::ptz_command(&camera.client, endpoint, &camera.profile.token, &command)
        .await
        .map_err(|error| (StatusCode::BAD_GATEWAY, error.to_string()))?;
    let _ = state.tx.send(RealtimeEvent::CamerasChanged);
    record_activity(
        &state,
        "camera",
        format!("{} moved", camera.config.name),
        "An ONVIF PTZ command was sent over the local network.".into(),
        "Camera position changed".into(),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn imaging(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<OnvifImagingInput>,
) -> Result<StatusCode, (StatusCode, String)> {
    crate::onvif_runtime::apply_control(&state, &id, input)
        .await
        .map_err(|error| (error.status(), error.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn snapshot(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    snapshot_for(&state, &id).await
}

pub(crate) async fn snapshot_for(state: &AppState, id: &str) -> Result<Response, StatusCode> {
    let camera = state.onvif.camera(id).await.ok_or(StatusCode::NOT_FOUND)?;
    let target = camera.proxy_target();
    if target.snapshot_url.is_empty() {
        let bytes =
            generic_camera::request_rtsp_snapshot(&state.config.load().onvif.ffmpeg_path, &target)
                .await
                .map_err(|error| {
                    tracing::warn!(camera = %id, %error, "ONVIF RTSP snapshot failed");
                    StatusCode::BAD_GATEWAY
                })?;
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from(bytes))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    }
    let response = generic_camera::request_snapshot(&target)
        .await
        .map_err(|error| {
            tracing::warn!(camera = %id, %error, "ONVIF snapshot failed");
            StatusCode::BAD_GATEWAY
        })?;
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static("image/jpeg"));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub(crate) async fn stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    let camera = state.onvif.camera(&id).await.ok_or(StatusCode::NOT_FOUND)?;
    let target = camera.proxy_target();
    if target.rtsp_url.is_empty() {
        return Err(StatusCode::METHOD_NOT_ALLOWED);
    }
    let stream =
        generic_camera::request_rtsp_stream(&state.config.load().onvif.ffmpeg_path, &target)
            .map_err(|error| {
                tracing::warn!(camera = %id, %error, "ONVIF RTSP stream failed");
                StatusCode::BAD_GATEWAY
            })?;
    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "multipart/x-mixed-replace; boundary=frame",
        )
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(stream))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub(crate) async fn recording_stream(
    State(state): State<AppState>,
    Path((id, recording_id)): Path<(String, String)>,
) -> Result<Response, StatusCode> {
    let camera = state.onvif.camera(&id).await.ok_or(StatusCode::NOT_FOUND)?;
    let endpoint = camera
        .endpoints
        .replay
        .as_ref()
        .ok_or(StatusCode::METHOD_NOT_ALLOWED)?;
    let recording_token = recording_token(&camera, &recording_id).ok_or(StatusCode::NOT_FOUND)?;
    let uri = onvif::replay_uri(&camera.client, endpoint, recording_token)
        .await
        .map_err(|error| {
            tracing::warn!(camera = %id, %error, "ONVIF replay URI request failed");
            StatusCode::BAD_GATEWAY
        })?;
    let mut target = camera.proxy_target();
    target.rtsp_url = uri.to_string();
    let stream =
        generic_camera::request_rtsp_stream(&state.config.load().onvif.ffmpeg_path, &target)
            .map_err(|error| {
                tracing::warn!(camera = %id, %error, "ONVIF recording replay failed");
                StatusCode::BAD_GATEWAY
            })?;
    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "multipart/x-mixed-replace; boundary=frame",
        )
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(stream))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn recording_token<'a>(
    camera: &'a crate::onvif_state::OnvifRuntimeCamera,
    recording_id: &str,
) -> Option<&'a str> {
    camera
        .recording_inventory
        .recordings
        .iter()
        .find(|recording| onvif::recording_id(&recording.token) == recording_id)
        .map(|recording| recording.token.as_str())
}

fn ptz_command(
    camera: &crate::onvif_state::OnvifRuntimeCamera,
    input: OnvifPtzInput,
) -> Result<onvif::PtzCommand, (StatusCode, String)> {
    let speed_vector = |speed: Option<f32>, pan_tilt: bool, zoom: bool| {
        speed.map(|speed| onvif::PtzVector {
            pan: pan_tilt.then_some(speed),
            tilt: pan_tilt.then_some(speed),
            zoom: zoom.then_some(speed),
        })
    };
    let command = match input {
        OnvifPtzInput::Continuous {
            pan,
            tilt,
            zoom,
            duration_ms,
        } => onvif::PtzCommand::Continuous {
            velocity: onvif::PtzVector { pan, tilt, zoom },
            duration_ms,
        },
        OnvifPtzInput::Relative {
            pan,
            tilt,
            zoom,
            speed,
        } => onvif::PtzCommand::Relative {
            translation: onvif::PtzVector { pan, tilt, zoom },
            speed: speed_vector(speed, pan.is_some(), zoom.is_some()),
        },
        OnvifPtzInput::Absolute {
            pan,
            tilt,
            zoom,
            speed,
        } => onvif::PtzCommand::Absolute {
            position: onvif::PtzVector { pan, tilt, zoom },
            speed: speed_vector(speed, pan.is_some(), zoom.is_some()),
        },
        OnvifPtzInput::GotoPreset { token } => {
            if !camera.presets.iter().any(|preset| preset.token == token) {
                return Err((
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Camera did not report that PTZ preset".into(),
                ));
            }
            onvif::PtzCommand::GotoPreset { token, speed: None }
        }
        OnvifPtzInput::Stop { pan_tilt, zoom } => onvif::PtzCommand::Stop { pan_tilt, zoom },
    };
    Ok(command)
}

fn candidate_id(endpoint_reference: &str) -> Option<String> {
    let normalized = onvif::address(endpoint_reference);
    let value = normalized.strip_prefix("onvif:")?;
    let id = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .take(80)
        .collect::<String>();
    (!id.is_empty()).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::OnvifCameraConfig,
        domain::{CameraChannel, CameraDevice, CameraRecordingMode},
        integrations::onvif::{MediaProfile, PtzPreset, ServiceClient, ServiceEndpoints},
        onvif_state::OnvifRuntimeCamera,
    };
    use reqwest::Url;

    fn camera() -> OnvifRuntimeCamera {
        let endpoint = Url::parse("http://10.0.0.20/onvif/device_service").expect("URL");
        OnvifRuntimeCamera {
            id: "onvif:front".into(),
            address: "onvif:front".into(),
            config: OnvifCameraConfig::default(),
            client: ServiceClient::new(&endpoint, None, true, 2).expect("client"),
            information: crate::integrations::onvif::DeviceInformation::default(),
            endpoints: ServiceEndpoints::default(),
            media_version: crate::integrations::onvif::MediaVersion::One,
            profile: MediaProfile::default(),
            profiles: vec![],
            presets: vec![PtzPreset {
                token: "door".into(),
                name: "Door".into(),
            }],
            imaging: None,
            auxiliary_commands: vec![],
            wiper_active: None,
            recording_inventory: crate::integrations::onvif::RecordingInventory::default(),
            snapshot_uri: None,
            stream_uri: None,
            device: CameraDevice {
                id: "onvif:front".into(),
                name: "Front".into(),
                model: "Camera".into(),
                integration: "onvif".into(),
                live_stream_url: None,
                online: true,
                recording: false,
                recording_mode: CameraRecordingMode::Never,
                motion_detection: false,
                firmware: None,
                ip_address: None,
                network_client_id: None,
                connected_to: None,
                connected_to_id: None,
                poe_power_w: None,
                has_smart_detect: false,
                has_package_camera: false,
                has_speaker: false,
                microphone_enabled: false,
                last_seen: None,
                channels: vec![CameraChannel {
                    id: 0,
                    name: "Main".into(),
                    width: 1280,
                    height: 720,
                    fps: 15,
                }],
            },
        }
    }

    #[test]
    fn accepts_only_presets_reported_by_the_camera() {
        assert!(
            ptz_command(
                &camera(),
                OnvifPtzInput::GotoPreset {
                    token: "door".into()
                }
            )
            .is_ok()
        );
        assert!(
            ptz_command(
                &camera(),
                OnvifPtzInput::GotoPreset {
                    token: "roof".into()
                }
            )
            .is_err()
        );
    }

    #[test]
    fn normalizes_discovery_references_for_configuration() {
        assert_eq!(candidate_id("urn:uuid:ABC:123").as_deref(), Some("abc-123"));
    }

    #[test]
    fn resolves_only_opaque_handles_for_reported_recordings() {
        let mut camera = camera();
        camera.recording_inventory.recordings = vec![onvif::Recording {
            token: "private-vendor-token".into(),
            ..Default::default()
        }];
        let handle = onvif::recording_id("private-vendor-token");
        assert_eq!(
            recording_token(&camera, &handle),
            Some("private-vendor-token")
        );
        assert_eq!(recording_token(&camera, "private-vendor-token"), None);
    }
}

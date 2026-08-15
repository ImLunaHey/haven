use crate::media_api::safe_jellyfin_id;
use crate::state_engine::apply_event;
use crate::unifi_client::shared_authenticated_client;
use crate::virtual_runtime::device_is_virtual;
use crate::{activity_runtime::record_activity, automation_runs::persist_platform_now, *};
use axum::{body::Bytes, http::HeaderMap};
use serde::Deserialize;

pub(crate) async fn cameras(State(s): State<AppState>) -> Json<Vec<CameraDevice>> {
    let mut cameras = s.cameras.read().await.clone();
    cameras.extend(s.generic_cameras.read().await.clone());
    let reolink = s.reolink_cameras.read().await.clone();
    let reolink_hosts = reolink
        .iter()
        .filter_map(|camera| camera.ip_address.clone())
        .collect::<std::collections::HashSet<_>>();
    cameras.extend(reolink);
    cameras.extend(s.ring_cameras.read().await.clone());
    cameras.extend(s.nest_cameras.read().await.clone());
    cameras.extend(s.netatmo_cameras.read().await.clone());
    cameras.extend(s.august_cameras.read().await.clone());
    cameras.extend(s.yale_cameras.read().await.clone());
    cameras.extend(s.doorbird_cameras.read().await.clone());
    cameras.extend(s.onvif.cameras().await.into_iter().filter(|camera| {
        camera
            .ip_address
            .as_deref()
            .is_none_or(|address| !reolink_hosts.contains(address))
    }));
    let home = s.home.read().await;
    cameras.extend(virtual_cameras(&home));
    Json(cameras)
}

pub(crate) async fn protect_diagnostics(State(state): State<AppState>) -> Json<ProtectDiagnostics> {
    let config = state.config.load().unifi.clone();
    let cameras = state.cameras.read().await;
    let status = state.protect_status.read().await.clone();
    let management_access = state.protect_management_access.read().await.clone();
    let online_camera_count = cameras.iter().filter(|camera| camera.online).count();
    let detail = match (&status[..], &management_access) {
        ("disabled", _) => "UniFi Protect is disabled in the local configuration.",
        ("connected", ProtectManagementAccess::Denied) => {
            "Live view and events work, but the dedicated UniFi account needs Protect camera-management permission before Haven can change recording settings."
        }
        ("connected", ProtectManagementAccess::Allowed) => {
            "Live view, events and camera-management controls are available locally."
        }
        ("connected", ProtectManagementAccess::Unknown) => {
            "Live view and events are available. Management permission will be verified on the first camera setting change."
        }
        _ => "Haven cannot currently reach the local UniFi Protect service.",
    };
    Json(ProtectDiagnostics {
        enabled: config.enabled && config.protect_enabled,
        status: status.clone(),
        camera_count: cameras.len(),
        online_camera_count,
        live_view_available: status == "connected" && online_camera_count > 0,
        event_timeline_available: status == "connected"
            && state.protect_events_initialized.load(Ordering::Acquire),
        management_access,
        detail: detail.into(),
    })
}

fn virtual_cameras(home: &Home) -> Vec<CameraDevice> {
    home.rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| {
            device_is_virtual(device)
                && device
                    .capabilities
                    .iter()
                    .any(|capability| capability.kind == CapabilityKind::CameraStream)
        })
        .map(|device| {
            let recording_mode = device
                .capabilities
                .iter()
                .find(|capability| capability.kind == CapabilityKind::Enumeration)
                .and_then(|capability| match &capability.value {
                    CapabilityValue::Text(value) => Some(value.as_str()),
                    _ => None,
                });
            CameraDevice {
                id: device.id.to_string(),
                name: device.name.clone(),
                model: device
                    .metadata
                    .model
                    .clone()
                    .unwrap_or_else(|| "Virtual camera".into()),
                integration: "virtual".into(),
                live_stream_url: None,
                online: device.available,
                recording: recording_mode != Some("never"),
                recording_mode: match recording_mode {
                    Some("always") => CameraRecordingMode::Always,
                    Some("never") => CameraRecordingMode::Never,
                    _ => CameraRecordingMode::Detections,
                },
                motion_detection: device.capabilities.iter().any(|capability| {
                    capability.kind == CapabilityKind::Motion
                        && capability.value.boolean() == Some(true)
                }),
                firmware: Some("virtual-1".into()),
                ip_address: None,
                network_client_id: None,
                connected_to: Some("Haven virtual device engine".into()),
                connected_to_id: None,
                poe_power_w: None,
                has_smart_detect: true,
                has_package_camera: false,
                has_speaker: true,
                microphone_enabled: true,
                last_seen: device.metadata.last_seen,
                channels: vec![CameraChannel {
                    id: 0,
                    name: "High".into(),
                    width: 1280,
                    height: 720,
                    fps: 15,
                }],
            }
        })
        .collect()
}

pub(crate) async fn update_camera_recording(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<CameraRecordingInput>,
) -> Result<StatusCode, StatusCode> {
    if id.starts_with("onvif:") {
        return if s.onvif.camera(&id).await.is_some() {
            Err(StatusCode::METHOD_NOT_ALLOWED)
        } else {
            Err(StatusCode::NOT_FOUND)
        };
    }
    if id.starts_with("reolink:") {
        return if s
            .reolink_cameras
            .read()
            .await
            .iter()
            .any(|camera| camera.id == id)
        {
            Err(StatusCode::METHOD_NOT_ALLOWED)
        } else {
            Err(StatusCode::NOT_FOUND)
        };
    }
    if id.starts_with("ring:") {
        return if s
            .ring_cameras
            .read()
            .await
            .iter()
            .any(|camera| camera.id == id)
        {
            Err(StatusCode::METHOD_NOT_ALLOWED)
        } else {
            Err(StatusCode::NOT_FOUND)
        };
    }
    if id.starts_with("doorbird:") {
        return if s
            .doorbird_cameras
            .read()
            .await
            .iter()
            .any(|camera| camera.id == id)
        {
            Err(StatusCode::METHOD_NOT_ALLOWED)
        } else {
            Err(StatusCode::NOT_FOUND)
        };
    }
    if id.starts_with("generic:") {
        return if s
            .generic_cameras
            .read()
            .await
            .iter()
            .any(|camera| camera.id == id)
        {
            Err(StatusCode::METHOD_NOT_ALLOWED)
        } else {
            Err(StatusCode::NOT_FOUND)
        };
    }
    if let Ok(device_id) = Uuid::parse_str(&id) {
        let capabilities = {
            let home = s.home.read().await;
            home.rooms
                .iter()
                .flat_map(|room| &room.devices)
                .find(|device| device.id == device_id && device_is_virtual(device))
                .filter(|device| {
                    device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::CameraStream)
                })
                .map(|device| {
                    device
                        .capabilities
                        .iter()
                        .filter_map(|capability| match capability.kind {
                            CapabilityKind::Enumeration => Some((
                                capability.id,
                                CapabilityValue::Text(
                                    match input.mode {
                                        CameraRecordingMode::Never => "never",
                                        CameraRecordingMode::Detections => "detections",
                                        CameraRecordingMode::Always => "always",
                                    }
                                    .into(),
                                ),
                            )),
                            CapabilityKind::Motion => Some((
                                capability.id,
                                CapabilityValue::Boolean(input.motion_detection),
                            )),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                })
        };
        if let Some(capabilities) = capabilities {
            for (capability_id, value) in capabilities {
                apply_event(&s, device_id, capability_id, value, "virtual").await?;
            }
            persist_platform_now(&s).await;
            let _ = s.tx.send(RealtimeEvent::CamerasChanged);
            return Ok(StatusCode::NO_CONTENT);
        }
    }
    if !safe_jellyfin_id(&id) || !s.cameras.read().await.iter().any(|camera| camera.id == id) {
        return Err(StatusCode::NOT_FOUND);
    }
    let config = s.config.load().unifi.clone();
    if !config.enabled || !config.protect_enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let (client, base) = shared_authenticated_client(&s, &config)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let mode = match input.mode {
        CameraRecordingMode::Never => "never",
        CameraRecordingMode::Detections => "detections",
        CameraRecordingMode::Always => "always",
    };
    let response = client
        .patch(format!("{base}/proxy/protect/api/cameras/{id}"))
        .json(&serde_json::json!({
            "recordingSettings": {
                "mode": mode,
                "enableMotionDetection": input.motion_detection
            }
        }))
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            *s.unifi_session.lock().await = None;
            *s.protect_management_access.write().await = ProtectManagementAccess::Denied;
            return Err(StatusCode::FORBIDDEN);
        }
        tracing::warn!(status = %response.status(), camera_id = %id, "Protect rejected camera recording settings");
        return Err(StatusCode::BAD_GATEWAY);
    }
    *s.protect_management_access.write().await = ProtectManagementAccess::Allowed;
    if let Some(camera) = s
        .cameras
        .write()
        .await
        .iter_mut()
        .find(|camera| camera.id == id)
    {
        camera.recording_mode = input.mode;
        camera.motion_detection = input.motion_detection;
    }
    let _ = s.tx.send(RealtimeEvent::CamerasChanged);
    record_activity(
        &s,
        "camera",
        "Camera recording settings changed".into(),
        "An owner updated a local Protect camera.".into(),
        format!("Recording mode is now {mode}."),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub(crate) struct CameraEventsQuery {
    camera_id: Option<String>,
    limit: Option<usize>,
}

pub(crate) async fn camera_events(
    State(s): State<AppState>,
    Query(query): Query<CameraEventsQuery>,
) -> Json<Vec<CameraEvent>> {
    let limit = query.limit.unwrap_or(100).clamp(1, 500);
    Json(
        s.camera_events
            .read()
            .await
            .iter()
            .rev()
            .filter(|event| {
                query
                    .camera_id
                    .as_deref()
                    .is_none_or(|camera_id| event.camera_id.as_deref() == Some(camera_id))
            })
            .take(limit)
            .cloned()
            .collect(),
    )
}

pub(crate) async fn camera_event_thumbnail(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<CameraSnapshotQuery>,
) -> Result<Response, StatusCode> {
    let event = s
        .camera_events
        .read()
        .await
        .iter()
        .find(|event| event.id == id && event.has_thumbnail)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let width = query.width.unwrap_or(640).clamp(320, 1920);
    let height = query.height.unwrap_or(360).clamp(180, 1080);
    if event.source_type == "onvif"
        && let Some(camera_id) = event.camera_id.as_deref()
    {
        return crate::onvif_api::snapshot_for(&s, camera_id).await;
    }
    if event.source_type == "nest" {
        return crate::nest_media_api::event_image(&s, &event.id, event.camera_id.as_deref()).await;
    }
    if event.source_type == "reolink"
        && let Some(camera_id) = event.camera_id.as_deref()
    {
        return reolink_snapshot_for(&s, camera_id).await;
    }
    if matches!(event.source_type.as_str(), "august" | "yale")
        && let Some(camera_id) = event.camera_id.as_deref()
    {
        return yalexs_snapshot_for(&s, camera_id).await;
    }
    if event.source_type == "netatmo"
        && let Some(camera_id) = event.camera_id.as_deref()
    {
        return netatmo_snapshot_for(&s, camera_id).await;
    }
    proxy_protect_media(
        &s,
        format!(
            "/proxy/protect/api/thumbnails/e-{}?w={width}&h={height}",
            event.id
        ),
        "image/jpeg",
    )
    .await
}

pub(crate) async fn camera_event_clip(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    let event = s
        .camera_events
        .read()
        .await
        .iter()
        .find(|event| event.id == id && event.has_clip)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if event.source_type == "ring" {
        return crate::ring_media_api::event_clip(&s, &event.id).await;
    }
    let camera_id = event.camera_id.ok_or(StatusCode::NOT_FOUND)?;
    let end = event.ended_at.ok_or(StatusCode::NOT_FOUND)?;
    proxy_protect_media(
        &s,
        format!(
            "/proxy/protect/api/video/export?camera={camera_id}&start={}&end={}&channel=0",
            event.started_at.timestamp_millis(),
            end.timestamp_millis()
        ),
        "video/mp4",
    )
    .await
}

async fn proxy_protect_media(
    state: &AppState,
    path: String,
    fallback_content_type: &'static str,
) -> Result<Response, StatusCode> {
    let config = state.config.load().unifi.clone();
    let (client, base) = shared_authenticated_client(state, &config)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Protect media authentication failed");
            StatusCode::BAD_GATEWAY
        })?;
    let mut request = client.get(format!("{base}{path}"));
    if !config.api_key.trim().is_empty() {
        request = request.header("X-API-Key", config.api_key.trim());
    }
    let response = request.send().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            *state.unifi_session.lock().await = None;
        }
        return Err(if response.status() == StatusCode::NOT_FOUND {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::BAD_GATEWAY
        });
    }
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| HeaderValue::from_static(fallback_content_type));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "private, max-age=30")
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Deserialize)]
pub(crate) struct CameraSnapshotQuery {
    width: Option<u32>,
    height: Option<u32>,
}

pub(crate) async fn camera_snapshot(
    State(s): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<CameraSnapshotQuery>,
) -> Result<Response, StatusCode> {
    if id.starts_with("onvif:") {
        return crate::onvif_api::snapshot_for(&s, &id).await;
    }
    if id.starts_with("reolink:") {
        return reolink_snapshot_for(&s, &id).await;
    }
    if let Some(device_id) = id.strip_prefix("ring:").filter(|value| !value.is_empty()) {
        let config = s.config.load().ring.clone();
        if !config.enabled {
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
        if !s.ring_devices.read().await.contains_key(device_id) {
            return Err(StatusCode::NOT_FOUND);
        }
        let client = integrations::ring::Client::new(config.timeout_seconds)
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        let bytes = client.snapshot(&config, device_id).await.map_err(|error| {
            tracing::warn!(%error, device_id, "Ring snapshot failed");
            StatusCode::BAD_GATEWAY
        })?;
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from(bytes))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    }
    if id.starts_with("august:") || id.starts_with("yale:") {
        return yalexs_snapshot_for(&s, &id).await;
    }
    if id.starts_with("netatmo:") {
        return netatmo_snapshot_for(&s, &id).await;
    }
    if let Some(identity) = id
        .strip_prefix("doorbird:")
        .filter(|value| !value.is_empty())
    {
        let config = s.config.load().doorbird.clone();
        if !config.enabled {
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
        let device = s
            .doorbird_devices
            .read()
            .await
            .get(identity)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)?;
        let target = config
            .devices
            .iter()
            .find(|target| target.id == device.config_id)
            .ok_or(StatusCode::NOT_FOUND)?;
        let client = integrations::doorbird::Client::new(target, config.timeout_seconds)
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        let bytes = client.snapshot().await.map_err(|error| {
            tracing::warn!(%error, identity, "DoorBird snapshot failed");
            match error {
                integrations::doorbird::DoorBirdError::Authentication => StatusCode::UNAUTHORIZED,
                _ => StatusCode::BAD_GATEWAY,
            }
        })?;
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from(bytes))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    }
    if let Some(target) = s
        .config
        .load()
        .generic_camera
        .cameras
        .iter()
        .find(|target| integrations::generic_camera::camera_id(&target.id) == id)
        .cloned()
    {
        if !s.config.load().generic_camera.enabled {
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
        if target.snapshot_url.is_empty() && !target.rtsp_url.is_empty() {
            let bytes = integrations::generic_camera::request_rtsp_snapshot(
                &s.config.load().generic_camera.ffmpeg_path,
                &target,
            )
            .await
            .map_err(|error| {
                tracing::warn!(camera = %target.id, %error, "generic camera RTSP snapshot failed");
                StatusCode::BAD_GATEWAY
            })?;
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/jpeg")
                .header(header::CACHE_CONTROL, "no-store")
                .body(Body::from(bytes))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
        } else {
            let response = integrations::generic_camera::request_snapshot(&target)
                .await
                .map_err(|error| {
                    tracing::warn!(camera = %target.id, %error, "generic camera snapshot failed");
                    StatusCode::BAD_GATEWAY
                })?;
            let content_type = response
                .headers()
                .get(header::CONTENT_TYPE)
                .cloned()
                .unwrap_or_else(|| HeaderValue::from_static("image/jpeg"));
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, content_type)
                .header(header::CACHE_CONTROL, "no-store")
                .body(Body::from_stream(response.bytes_stream()))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
    if let Ok(device_id) = Uuid::parse_str(&id) {
        let name = s
            .home
            .read()
            .await
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| {
                device.id == device_id
                    && device_is_virtual(device)
                    && device
                        .capabilities
                        .iter()
                        .any(|capability| capability.kind == CapabilityKind::CameraStream)
            })
            .map(|device| device.name.clone());
        if let Some(name) = name {
            let width = query.width.unwrap_or(1280).clamp(320, 2688);
            let height = query.height.unwrap_or(720).clamp(180, 1512);
            let safe_name = name
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="100%" height="100%" fill="#111318"/><circle cx="50%" cy="45%" r="54" fill="none" stroke="#6d7480" stroke-width="5"/><circle cx="50%" cy="45%" r="19" fill="#6d7480"/><text x="50%" y="62%" fill="#f4f5f7" font-family="system-ui,sans-serif" font-size="30" text-anchor="middle">{safe_name}</text><text x="50%" y="69%" fill="#8f98a6" font-family="system-ui,sans-serif" font-size="20" text-anchor="middle">Virtual live preview</text></svg>"##
            );
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/svg+xml")
                .header(header::CACHE_CONTROL, "no-store")
                .body(Body::from(svg))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
    if !s.cameras.read().await.iter().any(|camera| camera.id == id) {
        return Err(StatusCode::NOT_FOUND);
    }
    let width = query.width.unwrap_or(1280).clamp(320, 2688);
    let height = query.height.unwrap_or(720).clamp(180, 1512);
    let config = s.config.load().unifi.clone();
    let (client, base) = shared_authenticated_client(&s, &config)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Protect snapshot authentication failed");
            StatusCode::BAD_GATEWAY
        })?;
    let response = request_camera_snapshot(&client, &base, &config, &id, width, height)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            *s.unifi_session.lock().await = None;
        }
        return Err(StatusCode::BAD_GATEWAY);
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/jpeg")
        .header(header::CACHE_CONTROL, "no-store, max-age=0")
        .body(Body::from(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn yalexs_snapshot_for(state: &AppState, id: &str) -> Result<Response, StatusCode> {
    let (brand, device_id) = if let Some(value) = id.strip_prefix("august:") {
        (integrations::yalexs::Brand::August, value)
    } else if let Some(value) = id.strip_prefix("yale:") {
        (integrations::yalexs::Brand::Yale, value)
    } else {
        return Err(StatusCode::NOT_FOUND);
    };
    if device_id.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }
    let config = match brand {
        integrations::yalexs::Brand::August => state.config.load().august.clone(),
        integrations::yalexs::Brand::Yale => state.config.load().yale.clone(),
    };
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = crate::yalexs_runtime::devices(state, brand)
        .read()
        .await
        .get(device_id)
        .filter(|device| device.family == integrations::yalexs::Family::Doorbell)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = integrations::yalexs::Client::new(brand, config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let response = client.image(&device).await.map_err(|error| {
        tracing::warn!(%error, provider = brand.id(), device_id, "doorbell snapshot failed");
        match error {
            integrations::yalexs::Error::Authentication => StatusCode::UNAUTHORIZED,
            integrations::yalexs::Error::Forbidden => StatusCode::FORBIDDEN,
            _ => StatusCode::BAD_GATEWAY,
        }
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

async fn netatmo_snapshot_for(state: &AppState, id: &str) -> Result<Response, StatusCode> {
    let device_id = id
        .strip_prefix("netatmo:")
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::NOT_FOUND)?;
    let config = state.config.load().netatmo.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .netatmo_devices
        .read()
        .await
        .get(device_id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    if integrations::netatmo::camera(&device).is_none() {
        return Err(StatusCode::NOT_FOUND);
    }
    let client = integrations::netatmo::Client::new(config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let response = client.snapshot(&config, &device).await.map_err(|error| {
        tracing::warn!(%error, device_id, "Netatmo snapshot failed");
        match error {
            integrations::netatmo::Error::Authentication => StatusCode::UNAUTHORIZED,
            integrations::netatmo::Error::Forbidden => StatusCode::FORBIDDEN,
            _ => StatusCode::BAD_GATEWAY,
        }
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

pub(crate) async fn doorbird_talkback(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    audio: Bytes,
) -> Result<StatusCode, StatusCode> {
    let identity = id
        .strip_prefix("doorbird:")
        .filter(|value| !value.is_empty())
        .ok_or(StatusCode::NOT_FOUND)?;
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if content_type.split(';').next() != Some("audio/basic")
        || audio.is_empty()
        || audio.len() > 80_000
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let address = integrations::doorbird::device_address(identity);
    let protected = {
        let home = state.home.read().await;
        home.devices()
            .find(|device| device.metadata.address.as_deref() == Some(&address))
            .is_some_and(|device| {
                device.metadata.control_policy == Some(DeviceControlPolicy::Protected)
            })
    };
    if !protected {
        return Err(StatusCode::FORBIDDEN);
    }
    let config = state.config.load().doorbird.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let device = state
        .doorbird_devices
        .read()
        .await
        .get(identity)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let target = config
        .devices
        .iter()
        .find(|target| target.id == device.config_id)
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = integrations::doorbird::Client::new(target, config.timeout_seconds)
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    client
        .transmit_audio(audio.to_vec())
        .await
        .map_err(|error| {
            tracing::warn!(%error, identity, "DoorBird talkback failed");
            match error {
                integrations::doorbird::DoorBirdError::Authentication => StatusCode::UNAUTHORIZED,
                integrations::doorbird::DoorBirdError::TalkbackUnavailable => StatusCode::CONFLICT,
                _ => StatusCode::BAD_GATEWAY,
            }
        })?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reolink_snapshot_for(state: &AppState, id: &str) -> Result<Response, StatusCode> {
    let target = state
        .reolink_targets
        .read()
        .await
        .get(id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let config = state.config.load().reolink.clone();
    if !config.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let host = config
        .cameras
        .iter()
        .find(|host| host.id.eq_ignore_ascii_case(&target.host_id))
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = state
        .reolink_clients
        .read()
        .await
        .get(&host.id)
        .cloned()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let bytes = client.snapshot(target.channel).await.map_err(|error| {
        tracing::warn!(%error, host_id = %target.host_id, channel = target.channel, "Reolink snapshot failed");
        StatusCode::BAD_GATEWAY
    })?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/jpeg")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub(crate) async fn camera_stream(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    if id.starts_with("onvif:") {
        return crate::onvif_api::stream(State(s), Path(id)).await;
    }
    let config = s.config.load();
    if !config.generic_camera.enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let target = config
        .generic_camera
        .cameras
        .iter()
        .find(|target| integrations::generic_camera::camera_id(&target.id) == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let ffmpeg_path = config.generic_camera.ffmpeg_path.clone();
    drop(config);
    if target.stream_url.is_empty() && !target.rtsp_url.is_empty() {
        let stream = integrations::generic_camera::request_rtsp_stream(&ffmpeg_path, &target)
            .map_err(|error| {
                tracing::warn!(camera = %target.id, %error, "generic camera RTSP stream failed");
                StatusCode::BAD_GATEWAY
            })?;
        return Response::builder()
            .status(StatusCode::OK)
            .header(
                header::CONTENT_TYPE,
                "multipart/x-mixed-replace; boundary=frame",
            )
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from_stream(stream))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    }
    let response = integrations::generic_camera::request_stream(&target)
        .await
        .map_err(|error| {
            tracing::warn!(camera = %target.id, %error, "generic camera MJPEG stream failed");
            StatusCode::BAD_GATEWAY
        })?;
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .ok_or(StatusCode::BAD_GATEWAY)?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(response.bytes_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn request_camera_snapshot(
    client: &reqwest::Client,
    base: &str,
    config: &config::UnifiConfig,
    id: &str,
    width: u32,
    height: u32,
) -> Result<reqwest::Response, reqwest::Error> {
    let mut request = client.get(format!(
        "{base}/proxy/protect/api/cameras/{id}/snapshot?width={width}&height={height}"
    ));
    if !config.api_key.trim().is_empty() {
        request = request.header("X-API-Key", config.api_key.trim());
    }
    request.send().await
}

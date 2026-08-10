use crate::*;

pub(crate) async fn auth_status(
    State(state): State<AppState>,
    request: Request,
) -> Json<AuthStatus> {
    let enabled = state.config.load().auth.enabled;
    let user = authenticated_user(&state, session_token(&request).map(str::to_owned)).await;
    Json(AuthStatus {
        enabled,
        authenticated: !enabled || user.is_some(),
        user,
    })
}

pub(crate) async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> Result<Response, StatusCode> {
    let config = state.config.load_full();
    if !config.auth.enabled {
        return Ok(Json(AuthStatus {
            enabled: false,
            authenticated: true,
            user: None,
        })
        .into_response());
    }
    let username_key = input.username.trim().to_lowercase();
    let now = Utc::now();
    {
        let mut failures = state.login_failures.write().await;
        let attempts = failures.entry(username_key.clone()).or_default();
        trim_login_failures(attempts, now, config.auth.lockout_seconds);
        if attempts.len() >= config.auth.max_attempts {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
    }
    let configured_user = config
        .auth
        .users
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(&username_key))
        .cloned();
    // Unknown users verify against a real configured hash too, keeping failure
    // timing close enough that account names are not disclosed over the LAN.
    let hash = configured_user
        .as_ref()
        .map(|user| user.password_hash.clone())
        .or_else(|| {
            config
                .auth
                .users
                .first()
                .map(|user| user.password_hash.clone())
        })
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let password = input.password;
    let valid = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).ok().is_some_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let Some(configured_user) = configured_user.filter(|_| valid) else {
        state
            .login_failures
            .write()
            .await
            .entry(username_key)
            .or_default()
            .push_back(now);
        return Err(StatusCode::UNAUTHORIZED);
    };
    state.login_failures.write().await.remove(&username_key);

    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let max_age = config.auth.session_hours * 60 * 60;
    {
        let mut sessions = state.sessions.write().await;
        sessions.retain(|_, session| session.expires_at > now);
        sessions.insert(
            token.clone(),
            AuthSession {
                username: configured_user.username.clone(),
                expires_at: now + Duration::hours(config.auth.session_hours),
            },
        );
    }
    let user = AuthenticatedUser {
        username: configured_user.username,
        name: configured_user.name,
        role: configured_user.role,
    };
    let cookie =
        format!("haven_session={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age={max_age}");
    let mut response = Json(AuthStatus {
        enabled: true,
        authenticated: true,
        user: Some(user),
    })
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    Ok(response)
}

pub(crate) async fn logout(State(state): State<AppState>, request: Request) -> Response {
    if let Some(token) = session_token(&request).map(str::to_owned) {
        state.sessions.write().await.remove(&token);
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_static("haven_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0"),
    );
    response
}

pub(crate) async fn authorize_request(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if !state.config.load().auth.enabled {
        return next.run(request).await;
    }
    let token = session_token(&request).map(str::to_owned);
    let Some(user) = authenticated_user(&state, token).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if !role_allows(&user.role, request.method(), request.uri().path()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

pub(crate) fn role_allows(role: &UserRole, method: &Method, path: &str) -> bool {
    match role {
        UserRole::Owner => true,
        UserRole::Member => {
            method != Method::DELETE
                && path != "/api/backups/restore"
                && path != "/api/integrations/settings"
                && path != "/api/notifications/delivery"
                && path != "/api/integrations/zigbee/network"
                && path != "/api/integrations/zigbee/backup/export"
                && !(method == Method::POST && path == "/api/integrations/matter/commissioning")
                && !(method == Method::POST && path == "/api/integrations/zigbee/backup")
                && !(method != Method::GET && path.starts_with("/api/integrations/zwave"))
                && path != "/api/integrations/zwave/backup/export"
                && !(method == Method::POST && path.ends_with("/firmware"))
                && !path.ends_with("/recording")
        }
        UserRole::Viewer => {
            matches!(method, &Method::GET | &Method::HEAD | &Method::OPTIONS)
                && path != "/api/integrations/zwave/backup/export"
        }
    }
}

pub(crate) async fn export_backup(State(state): State<AppState>) -> Response {
    let history = if let Some(pool) = &state.pool {
        match sqlx::query_as::<_, HistoryPoint>(
            "SELECT capability_id,timestamp,value FROM sensor_history ORDER BY timestamp",
        )
        .fetch_all(pool)
        .await
        {
            Ok(history) => history,
            Err(error) => {
                tracing::warn!(%error, "could not export persisted history; using memory buffer");
                state.history.read().await.iter().cloned().collect()
            }
        }
    } else {
        state.history.read().await.iter().cloned().collect()
    };
    let bundle = BackupBundle {
        format: "haven-backup".into(),
        version: 1,
        created_at: Utc::now(),
        snapshot: platform_snapshot(&state).await,
        history,
    };
    let mut response = Json(bundle).into_response();
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=haven-backup.json"),
    );
    response
}

pub(crate) async fn restore_backup(
    State(state): State<AppState>,
    Json(bundle): Json<BackupBundle>,
) -> Result<Json<BackupSummary>, StatusCode> {
    validate_backup(&bundle)?;
    if let Some(pool) = &state.pool {
        storage::save(pool, &bundle.snapshot)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "backup restore persistence failed");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        let mut transaction = pool.begin().await.map_err(|error| {
            tracing::warn!(%error, "backup history restore transaction failed");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
        sqlx::query("DELETE FROM sensor_history")
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "could not clear history during restore");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        for point in &bundle.history {
            sqlx::query(
                "INSERT INTO sensor_history (capability_id,timestamp,value) VALUES ($1,$2,$3)",
            )
            .bind(point.capability_id)
            .bind(point.timestamp)
            .bind(point.value)
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "could not restore history point");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        }
        transaction.commit().await.map_err(|error| {
            tracing::warn!(%error, "could not commit restored history");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    }
    let snapshot = bundle.snapshot;
    let summary = BackupSummary {
        restored_at: Utc::now(),
        rooms: snapshot.home.rooms.len(),
        devices: snapshot
            .home
            .rooms
            .iter()
            .map(|room| room.devices.len())
            .sum(),
        automations: snapshot.automations.len(),
        scenes: snapshot.scenes.len(),
        history_points: bundle.history.len(),
    };
    *state.home.write().await = snapshot.home;
    *state.scenes.write().await = snapshot.scenes;
    *state.automations.write().await = snapshot.automations;
    *state.runs.write().await = snapshot.runs;
    *state.notifications.write().await = snapshot.notifications;
    *state.activity.write().await = snapshot.activity;
    *state.calendar.write().await = snapshot.calendar;
    *state.todos.write().await = snapshot.todos;
    *state.scene_restore_points.write().await = snapshot.scene_restore_points;
    *state.certifications.write().await = snapshot.certifications;
    *state.pending_automations.write().await = snapshot.pending_automations;
    *state.history.write().await = bundle.history.into_iter().collect();
    if let Some(context) = snapshot.context {
        *state.context.write().await = context;
    }
    let _ = state.tx.send(RealtimeEvent::PlatformRestored {
        timestamp: summary.restored_at,
    });
    Ok(Json(summary))
}

pub(crate) async fn platform_snapshot(state: &AppState) -> storage::PlatformSnapshot {
    storage::PlatformSnapshot {
        home: state.home.read().await.clone(),
        scenes: state.scenes.read().await.clone(),
        automations: state.automations.read().await.clone(),
        runs: state.runs.read().await.clone(),
        notifications: state.notifications.read().await.clone(),
        activity: state.activity.read().await.clone(),
        context: Some(state.context.read().await.clone()),
        calendar: state.calendar.read().await.clone(),
        todos: state.todos.read().await.clone(),
        scene_restore_points: state.scene_restore_points.read().await.clone(),
        certifications: state.certifications.read().await.clone(),
        pending_automations: state.pending_automations.read().await.clone(),
    }
}

pub(crate) fn validate_backup(bundle: &BackupBundle) -> Result<(), StatusCode> {
    if bundle.format != "haven-backup" || bundle.version != 1 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if bundle.snapshot.home.name.trim().is_empty() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut room_ids = HashSet::new();
    let mut device_ids = HashSet::new();
    let mut capability_ids = HashSet::new();
    let mut capability_index = HashMap::new();
    for room in &bundle.snapshot.home.rooms {
        if !room_ids.insert(room.id) || room.name.trim().is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for device in &room.devices {
            if device.room_id != room.id
                || !device_ids.insert(device.id)
                || device.name.trim().is_empty()
            {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
            for capability in &device.capabilities {
                if !capability_ids.insert(capability.id) || !capability.accepts(&capability.value) {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                capability_index.insert(capability.id, (device.id, capability));
            }
        }
    }
    if bundle
        .history
        .iter()
        .any(|point| !point.value.is_finite() || !capability_ids.contains(&point.capability_id))
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut certification_ids = HashSet::new();
    if bundle.snapshot.certifications.iter().any(|certification| {
        !certification_ids.insert(certification.id)
            || !device_ids.contains(&certification.device_id)
            || certification.checks.is_empty()
    }) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut scene_ids = HashSet::new();
    for scene in &bundle.snapshot.scenes {
        if !scene_ids.insert(scene.id) || scene.name.trim().is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for action in &scene.actions {
            let Some((device_id, capability)) = capability_index.get(&action.capability_id) else {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            };
            if *device_id != action.device_id
                || !capability.writable
                || !capability.accepts(&action.value)
            {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
        }
    }
    for (restore_key, actions) in &bundle.snapshot.scene_restore_points {
        if !valid_restore_key(restore_key) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for action in actions {
            let Some((device_id, capability)) = capability_index.get(&action.capability_id) else {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            };
            if *device_id != action.device_id
                || !capability.writable
                || !capability.accepts(&action.value)
            {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
        }
    }
    let mut automation_ids = HashSet::new();
    for automation in &bundle.snapshot.automations {
        if !automation_ids.insert(automation.id) || automation.name.trim().is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let trigger_valid = match &automation.trigger {
            AutomationTrigger::CapabilityChanged { capability_id } => {
                capability_index.contains_key(capability_id)
            }
            AutomationTrigger::NumericAbove {
                capability_id,
                value,
            }
            | AutomationTrigger::NumericBelow {
                capability_id,
                value,
            } => capability_index
                .get(capability_id)
                .is_some_and(|(_, capability)| {
                    capability.value.number().is_some() && value.is_finite()
                }),
            AutomationTrigger::BooleanBecameTrue { capability_id }
            | AutomationTrigger::BooleanBecameFalse { capability_id } => capability_index
                .get(capability_id)
                .is_some_and(|(_, capability)| capability.value.boolean().is_some()),
            AutomationTrigger::EventReceived {
                capability_id,
                value,
            } => capability_index
                .get(capability_id)
                .is_some_and(|(_, capability)| {
                    matches!(
                        capability.kind,
                        CapabilityKind::ButtonEvent | CapabilityKind::DimmerEvent
                    ) && value.as_ref().is_none_or(|value| !value.trim().is_empty())
                }),
            AutomationTrigger::Time { time, .. } => {
                if NaiveTime::parse_from_str(time, "%H:%M").is_err() {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                true
            }
            AutomationTrigger::HouseholdModeChanged { .. } => true,
            AutomationTrigger::CameraEvent {
                camera_id,
                kind,
                detection,
            } => {
                camera_id
                    .as_ref()
                    .is_none_or(|camera_id| !camera_id.trim().is_empty())
                    && (kind.is_some() || detection.is_some())
            }
            AutomationTrigger::MediaPlayback { device_name, .. } => device_name
                .as_ref()
                .is_none_or(|device_name| !device_name.trim().is_empty()),
            AutomationTrigger::Manual => true,
        };
        if !trigger_valid {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        for condition in &automation.conditions {
            match condition {
                AutomationCondition::Comparison {
                    capability_id,
                    value,
                    ..
                } if capability_index
                    .get(capability_id)
                    .is_none_or(|(_, capability)| !capability.accepts(value)) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::CapabilityComparison {
                    left_capability_id,
                    right_capability_id,
                    margin,
                    ..
                } if !margin.is_finite()
                    || *margin < 0.0
                    || [left_capability_id, right_capability_id].iter().any(|id| {
                        capability_index
                            .get(id)
                            .is_none_or(|(_, capability)| capability.value.number().is_none())
                    }) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::RoomOccupancy { room_id, .. }
                    if !room_ids.contains(room_id) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::TimeRange { start, end }
                    if NaiveTime::parse_from_str(start, "%H:%M").is_err()
                        || NaiveTime::parse_from_str(end, "%H:%M").is_err() =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationCondition::SunBelowHorizon { offset_minutes }
                    if !(-180..=180).contains(offset_minutes) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                _ => {}
            }
        }
        for action in &automation.actions {
            match action {
                AutomationAction::SetCapability {
                    device_id,
                    capability_id,
                    value,
                } => {
                    let Some((expected_device, capability)) = capability_index.get(capability_id)
                    else {
                        return Err(StatusCode::UNPROCESSABLE_ENTITY);
                    };
                    if expected_device != device_id
                        || !capability.writable
                        || !capability.accepts(value)
                    {
                        return Err(StatusCode::UNPROCESSABLE_ENTITY);
                    }
                }
                AutomationAction::ActivateScene { scene_id }
                | AutomationAction::ActivateSceneWithRestore { scene_id, .. }
                    if !scene_ids.contains(scene_id) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationAction::ActivateSceneWithRestore { restore_key, .. }
                | AutomationAction::RestoreScene { restore_key }
                    if !valid_restore_key(restore_key) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationAction::ControlMedia { device_name, .. }
                    if device_name
                        .as_ref()
                        .is_some_and(|name| name.trim().is_empty()) =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                AutomationAction::CreateNotification { message }
                | AutomationAction::LogEvent { message }
                    if message.trim().is_empty() =>
                {
                    return Err(StatusCode::UNPROCESSABLE_ENTITY);
                }
                _ => {}
            }
        }
    }
    if bundle
        .snapshot
        .runs
        .iter()
        .any(|run| !automation_ids.contains(&run.automation_id))
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(())
}

pub(crate) fn trim_login_failures(
    failures: &mut VecDeque<chrono::DateTime<Utc>>,
    now: chrono::DateTime<Utc>,
    lockout_seconds: i64,
) {
    let cutoff = now - Duration::seconds(lockout_seconds);
    while failures.front().is_some_and(|failure| *failure <= cutoff) {
        failures.pop_front();
    }
}

async fn authenticated_user(state: &AppState, token: Option<String>) -> Option<AuthenticatedUser> {
    let token = token?;
    let session = state.sessions.read().await.get(&token).cloned()?;
    if session.expires_at <= Utc::now() {
        state.sessions.write().await.remove(&token);
        return None;
    }
    state
        .config
        .load()
        .auth
        .users
        .iter()
        .find(|user| user.username == session.username)
        .map(|user| AuthenticatedUser {
            username: user.username.clone(),
            name: user.name.clone(),
            role: user.role.clone(),
        })
}

pub(crate) fn session_token(request: &Request) -> Option<&str> {
    request
        .headers()
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .map(str::trim)
        .find_map(|cookie| cookie.strip_prefix("haven_session="))
        .filter(|token| !token.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::{PasswordHasher, password_hash::SaltString};
    use axum::{body::Body, http::Request as HttpRequest};

    #[test]
    fn auth_roles_enforce_mutation_boundaries() {
        assert!(role_allows(
            &UserRole::Owner,
            &Method::DELETE,
            "/api/automations/1"
        ));
        assert!(role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/scenes/1/activate"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::DELETE,
            "/api/automations/1"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/backups/restore"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/integrations/zigbee/network"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::PUT,
            "/api/integrations/settings"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::GET,
            "/api/integrations/zigbee/backup/export"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/integrations/zigbee/backup"
        ));
        assert!(role_allows(
            &UserRole::Member,
            &Method::GET,
            "/api/devices/device/firmware"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/devices/device/firmware"
        ));
        assert!(role_allows(&UserRole::Viewer, &Method::GET, "/api/home"));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::PUT,
            "/api/cameras/camera/recording"
        ));
        assert!(!role_allows(
            &UserRole::Viewer,
            &Method::POST,
            "/api/context/mode"
        ));
    }

    #[test]
    fn login_failure_window_discards_expired_attempts() {
        let now = Utc::now();
        let mut failures = VecDeque::from([
            now - Duration::seconds(301),
            now - Duration::seconds(20),
            now - Duration::seconds(10),
        ]);
        trim_login_failures(&mut failures, now, 300);
        assert_eq!(failures.len(), 2);
    }

    #[test]
    fn backup_validation_rejects_dangling_scene_actions() {
        let (home, mut scenes, automations) = seed::seed();
        scenes[0].actions[0].device_id = Uuid::new_v4();
        let bundle = BackupBundle {
            format: "haven-backup".into(),
            version: 1,
            created_at: Utc::now(),
            snapshot: storage::PlatformSnapshot {
                home,
                scenes,
                automations,
                runs: VecDeque::new(),
                notifications: VecDeque::new(),
                activity: VecDeque::new(),
                context: None,
                calendar: vec![],
                todos: vec![],
                scene_restore_points: HashMap::new(),
                certifications: VecDeque::new(),
                pending_automations: VecDeque::new(),
            },
            history: vec![],
        };
        assert_eq!(
            validate_backup(&bundle),
            Err(StatusCode::UNPROCESSABLE_ENTITY)
        );
    }

    #[test]
    fn session_cookie_parser_ignores_unrelated_cookies() {
        let request = HttpRequest::builder()
            .header(
                header::COOKIE,
                "theme=dark; haven_session=secret-token; locale=en",
            )
            .body(Body::empty())
            .expect("valid request");
        assert_eq!(session_token(&request), Some("secret-token"));

        let unrelated = HttpRequest::builder()
            .header(header::COOKIE, "theme=dark")
            .body(Body::empty())
            .expect("valid request");
        assert_eq!(session_token(&unrelated), None);
    }

    #[test]
    fn generated_argon2_passwords_verify() {
        let salt = SaltString::encode_b64(b"a sufficiently long salt")
            .expect("valid deterministic test salt");
        let hash = Argon2::default()
            .hash_password(b"correct horse battery staple", &salt)
            .expect("hash password")
            .to_string();
        let parsed = PasswordHash::new(&hash).expect("parse password hash");
        assert!(
            Argon2::default()
                .verify_password(b"correct horse battery staple", &parsed)
                .is_ok()
        );
        assert!(
            Argon2::default()
                .verify_password(b"wrong password", &parsed)
                .is_err()
        );
    }
}

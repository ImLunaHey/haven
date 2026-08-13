use crate::{
    AppState, LoginInput,
    app_state::AuthSession,
    domain::{AuthStatus, AuthenticatedUser, UserRole},
};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Duration, Utc};
use std::collections::VecDeque;
use uuid::Uuid;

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
    enforce_login_rate_limit(&state, &username_key, now, &config).await?;
    let configured_user = config
        .auth
        .users
        .iter()
        .find(|user| user.username.eq_ignore_ascii_case(&username_key))
        .cloned();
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
    let valid = verify_password(input.password, hash).await?;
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

    let token = create_session(
        &state,
        &configured_user.username,
        now,
        config.auth.session_hours,
    )
    .await;
    let user = AuthenticatedUser {
        username: configured_user.username,
        name: configured_user.name,
        role: configured_user.role,
    };
    authenticated_response(user, token, config.auth.session_hours)
}

async fn enforce_login_rate_limit(
    state: &AppState,
    username: &str,
    now: DateTime<Utc>,
    config: &crate::config::Config,
) -> Result<(), StatusCode> {
    let mut failures = state.login_failures.write().await;
    let attempts = failures.entry(username.to_owned()).or_default();
    trim_login_failures(attempts, now, config.auth.lockout_seconds);
    if attempts.len() >= config.auth.max_attempts {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    Ok(())
}

async fn verify_password(password: String, hash: String) -> Result<bool, StatusCode> {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).ok().is_some_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn create_session(
    state: &AppState,
    username: &str,
    now: DateTime<Utc>,
    session_hours: i64,
) -> String {
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let mut sessions = state.sessions.write().await;
    sessions.retain(|_, session| session.expires_at > now);
    sessions.insert(
        token.clone(),
        AuthSession {
            username: username.into(),
            expires_at: now + Duration::hours(session_hours),
        },
    );
    token
}

fn authenticated_response(
    user: AuthenticatedUser,
    token: String,
    session_hours: i64,
) -> Result<Response, StatusCode> {
    let max_age = session_hours * 60 * 60;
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
                && !(method != Method::GET && path.starts_with("/api/notifications/"))
                && path != "/api/integrations/zigbee/network"
                && path != "/api/integrations/zigbee/backup/export"
                && !(method == Method::POST && path == "/api/integrations/matter/commissioning")
                && !(method == Method::POST && path == "/api/integrations/zigbee/backup")
                && !(method != Method::GET && path.starts_with("/api/integrations/zwave"))
                && !(method != Method::GET && path.starts_with("/api/integrations/apple-tv"))
                && path != "/api/integrations/zwave/backup/export"
                && !(method == Method::POST && path.ends_with("/firmware"))
                && !path.ends_with("/control-policy")
                && !path.ends_with("/protected-command")
                && !path.ends_with("/recording")
                && !(method != Method::GET && path.starts_with("/api/network/upnp-gateways"))
        }
        UserRole::Viewer => {
            matches!(method, &Method::GET | &Method::HEAD | &Method::OPTIONS)
                && path != "/api/integrations/zwave/backup/export"
        }
    }
}

pub(crate) fn trim_login_failures(
    failures: &mut VecDeque<DateTime<Utc>>,
    now: DateTime<Utc>,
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
            &Method::PUT,
            "/api/notifications/policy"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/network/upnp-gateways/upnp:gateway/port-mappings"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/integrations/apple-tv/pair/start"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::PUT,
            "/api/devices/1/control-policy"
        ));
        assert!(!role_allows(
            &UserRole::Member,
            &Method::POST,
            "/api/devices/1/capabilities/2/protected-command"
        ));
        assert!(role_allows(
            &UserRole::Member,
            &Method::GET,
            "/api/integrations/apple-tv"
        ));
        assert!(role_allows(&UserRole::Viewer, &Method::GET, "/api/home"));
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

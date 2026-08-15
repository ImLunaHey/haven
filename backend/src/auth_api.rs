use crate::{
    AppState,
    domain::{AuthStatus, AuthenticatedUser, UserRole},
};
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub(crate) async fn auth_status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Json<AuthStatus> {
    let enabled = state.config.load().auth.enabled;
    let user = authenticated_user(&state, &headers).await;
    Json(AuthStatus {
        enabled,
        authenticated: !enabled || user.is_some(),
        user,
    })
}

pub(crate) async fn authorize_request(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    if !state.config.load().auth.enabled {
        return next.run(request).await;
    }
    let Some(token) = lucid_auth::axum::session_token(&state.auth, request.headers()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let principal = match state.auth.principal(&token).await {
        Ok(Some(principal)) => principal,
        Ok(None) => return StatusCode::UNAUTHORIZED.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    if principal.assurance == lucid_auth::Assurance::PasswordPendingPasskey {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(role) = user_role(&principal.role) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    if !role_allows(&role, request.method(), request.uri().path()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    request.extensions_mut().insert(principal);
    next.run(request).await
}

async fn authenticated_user(state: &AppState, headers: &HeaderMap) -> Option<AuthenticatedUser> {
    let token = lucid_auth::axum::session_token(&state.auth, headers)?;
    let session = state.auth.session(&token).await.ok()??;
    let role = user_role(&session.user.role)?;
    Some(AuthenticatedUser {
        username: session
            .user
            .username
            .unwrap_or_else(|| session.user.id.to_string()),
        name: session.user.name,
        role,
    })
}

fn user_role(role: &str) -> Option<UserRole> {
    match role {
        "owner" => Some(UserRole::Owner),
        "member" => Some(UserRole::Member),
        "viewer" | "guest" => Some(UserRole::Viewer),
        _ => None,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn guests_receive_the_viewer_policy() {
        assert_eq!(user_role("guest"), Some(UserRole::Viewer));
        assert!(role_allows(&UserRole::Viewer, &Method::GET, "/api/home"));
        assert!(!role_allows(
            &UserRole::Viewer,
            &Method::POST,
            "/api/scenes/1/activate"
        ));
    }
}

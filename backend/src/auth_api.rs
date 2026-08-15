use crate::{
    AppState,
    access_policy::{AccessRole, authorize, owner_only},
    domain::{AuthStatus, AuthenticatedUser, UserRole},
};
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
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
    if principal.must_change_password {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "code": "PASSWORD_CHANGE_REQUIRED",
                "message": "Change the temporary password before using Haven"
            })),
        )
            .into_response();
    }
    if !authorize(&principal, request.method(), request.uri().path()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if owner_only(request.method(), request.uri().path()) && state.auth.step_up_required(&principal)
    {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "code": "STEP_UP_REQUIRED",
                "message": "Verify a passkey or recovery code before performing this action"
            })),
        )
            .into_response();
    }
    request.extensions_mut().insert(principal);
    next.run(request).await
}

async fn authenticated_user(state: &AppState, headers: &HeaderMap) -> Option<AuthenticatedUser> {
    let token = lucid_auth::axum::session_token(&state.auth, headers)?;
    state.auth.principal(&token).await.ok()??;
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
    match AccessRole::parse(role)? {
        AccessRole::Owner => Some(UserRole::Owner),
        AccessRole::Member => Some(UserRole::Member),
        AccessRole::Viewer | AccessRole::Guest => Some(UserRole::Viewer),
    }
}

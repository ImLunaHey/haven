use crate::{AppState, integrations::upnp};
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, Method, StatusCode},
};

pub(crate) async fn notify(
    State(state): State<AppState>,
    Path(token): Path<String>,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    if !is_notify(&method) {
        return StatusCode::METHOD_NOT_ALLOWED;
    }
    let notification = match upnp::validate_notification(
        header(&headers, "nt"),
        header(&headers, "nts"),
        header(&headers, "sid"),
        header(&headers, "seq"),
        &body,
    ) {
        Ok(notification) => notification,
        Err(error) => {
            tracing::debug!(%error, "rejected malformed UPnP event callback");
            return StatusCode::BAD_REQUEST;
        }
    };
    match state.upnp.accept_event(&token, &notification).await {
        Ok(Some(address)) => {
            state.upnp.publish_event(address);
            StatusCode::OK
        }
        Ok(None) => StatusCode::OK,
        Err(error) => {
            tracing::debug!(%error, "rejected unknown UPnP event callback");
            StatusCode::PRECONDITION_FAILED
        }
    }
}

fn is_notify(method: &Method) -> bool {
    method.as_str().eq_ignore_ascii_case("NOTIFY")
}

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_route_accepts_only_the_gena_notify_method() {
        assert!(is_notify(&Method::from_bytes(b"NOTIFY").expect("method")));
        assert!(!is_notify(&Method::POST));
    }
}

use crate::{
    AppState,
    apple_tv::{
        AppleTvForgetInput, AppleTvPairFinishInput, AppleTvPairFinishResult, AppleTvPairStartInput,
        AppleTvPairStartResult,
    },
};
use axum::{Json, extract::State, http::StatusCode};

pub(crate) async fn apple_tv_status(
    State(state): State<AppState>,
) -> Json<crate::apple_tv::AppleTvControllerState> {
    Json(state.apple_tv.status().await)
}

pub(crate) async fn start_apple_tv_pairing(
    State(state): State<AppState>,
    Json(input): Json<AppleTvPairStartInput>,
) -> Result<Json<AppleTvPairStartResult>, (StatusCode, String)> {
    if input.identifier.trim().is_empty() || !valid_protocol(&input.protocol) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Apple TV pairing request".into(),
        ));
    }
    state
        .apple_tv
        .pair_start(input.identifier, input.protocol.to_ascii_lowercase())
        .await
        .map(Json)
        .map_err(service_error)
}

pub(crate) async fn finish_apple_tv_pairing(
    State(state): State<AppState>,
    Json(input): Json<AppleTvPairFinishInput>,
) -> Result<Json<AppleTvPairFinishResult>, (StatusCode, String)> {
    if input.session_id.trim().is_empty() || !valid_pin(&input.pin) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Apple TV pairing PIN".into(),
        ));
    }
    state
        .apple_tv
        .pair_finish(input.session_id, input.pin)
        .await
        .map(Json)
        .map_err(service_error)
}

pub(crate) async fn forget_apple_tv(
    State(state): State<AppState>,
    Json(input): Json<AppleTvForgetInput>,
) -> Result<StatusCode, (StatusCode, String)> {
    if input.identifier.trim().is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Apple TV identifier".into(),
        ));
    }
    state.apple_tv.forget(input).await.map_err(service_error)?;
    Ok(StatusCode::NO_CONTENT)
}

fn service_error(error: crate::apple_tv::AppleTvError) -> (StatusCode, String) {
    let status = match error {
        crate::apple_tv::AppleTvError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        crate::apple_tv::AppleTvError::Request(_) => StatusCode::BAD_GATEWAY,
    };
    (status, error.to_string())
}

fn valid_protocol(protocol: &str) -> bool {
    protocol.eq_ignore_ascii_case("companion")
}

fn valid_pin(pin: &str) -> bool {
    !pin.is_empty() && pin.len() <= 8 && pin.chars().all(|value| value.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_protocols_are_deliberately_bounded() {
        assert!(valid_protocol("companion"));
        assert!(valid_protocol("Companion"));
        assert!(!valid_protocol("airplay"));
        assert!(!valid_protocol("raop"));
        assert!(!valid_protocol("homekit"));
        assert!(!valid_protocol(""));
    }

    #[test]
    fn pairing_pins_are_numeric_and_bounded() {
        assert!(valid_pin("1234"));
        assert!(valid_pin("000000"));
        assert!(!valid_pin(""));
        assert!(!valid_pin("12 34"));
        assert!(!valid_pin("123456789"));
    }
}

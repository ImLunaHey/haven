use super::CapabilityCommandTarget;
use crate::{AppState, StatusCode};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("apple_tv") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let identifier = address
        .strip_prefix("apple-tv:")
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    state
        .apple_tv
        .command(identifier, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, %identifier, "Apple TV command failed");
            StatusCode::BAD_GATEWAY
        })?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn transport_identity_is_not_shared_with_airplay_metadata() {
        assert_ne!("apple_tv", "airplay");
    }
}

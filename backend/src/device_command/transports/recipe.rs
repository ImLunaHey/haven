use crate::*;

use super::CapabilityCommandTarget;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    let Some(protocol) = target.protocol.as_deref() else {
        return Ok(false);
    };
    let Some(recipe) = crate::integration_recipes::find(protocol) else {
        return Ok(false);
    };
    if !recipe
        .commands
        .iter()
        .any(|command| command.capability == target.capability.kind)
    {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let recipe_target = state
        .config
        .load()
        .services
        .recipe_targets
        .iter()
        .find(|candidate| {
            candidate.domain.trim() == protocol
                && format!("service:{protocol}:{}", candidate.id) == address
        })
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .cookie_store(true)
        .build()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    integrations::recipe_monitor::command(&client, &recipe_target, &target.capability.kind, value)
        .await
        .map_err(|error| {
            tracing::warn!(%error, protocol, "integration recipe command failed");
            StatusCode::BAD_GATEWAY
        })?;
    Ok(true)
}

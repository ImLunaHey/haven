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
    let address = match protocol {
        "zigbee" | "matter" | "homekit" | "zwave" => target
            .address
            .as_deref()
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?,
        _ => return Ok(false),
    };
    match protocol {
        "zigbee" => state
            .zigbee
            .command(
                address.to_owned(),
                target.capability.kind.clone(),
                value.clone(),
            )
            .await
            .map_err(|error| command_error(error, protocol))?,
        "matter" => state
            .matter
            .command(address, target.capability.kind.clone(), value.clone())
            .await
            .map_err(|error| command_error(error, protocol))?,
        "homekit" => state
            .homekit
            .command(address, target.capability.kind.clone(), value.clone())
            .await
            .map_err(|error| command_error(error, protocol))?,
        "zwave" => state
            .zwave
            .command(address, target.capability.kind.clone(), value.clone())
            .await
            .map_err(|error| command_error(error, protocol))?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn command_error(error: impl std::fmt::Display, protocol: &str) -> StatusCode {
    tracing::warn!(%error, protocol, "native integration command failed");
    StatusCode::BAD_GATEWAY
}

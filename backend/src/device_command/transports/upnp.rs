use super::CapabilityCommandTarget;
use crate::{
    AppState, StatusCode, integration_ingest::ingest_observations_with_metadata, integrations::upnp,
};

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &crate::domain::CapabilityValue,
) -> Result<bool, StatusCode> {
    if target.protocol.as_deref() != Some("upnp") {
        return Ok(false);
    }
    let address = target
        .address
        .as_deref()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let device = state
        .upnp
        .device(address)
        .await
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let config = state.config.load().upnp.clone();
    let client = upnp::client(&config).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let connection = state.upnp.connection(address).await;
    upnp::command(
        &client,
        &device,
        &target.capability.kind,
        value,
        connection.as_ref(),
    )
    .await
    .map_err(|error| {
        tracing::warn!(%error, device = %device.name, "UPnP media command failed");
        StatusCode::BAD_GATEWAY
    })?;
    if ends_connection(&target.capability.kind, value)
        && let Some(connection) = state.upnp.take_connection(address).await
        && let Err(error) = upnp::complete_media_connection(&client, &device, connection).await
    {
        tracing::warn!(%error, device = %device.name, "DLNA connection cleanup failed");
    }
    let observations = upnp::observe(&client, &device).await;
    ingest_observations_with_metadata(
        state,
        address,
        &device.name,
        "upnp",
        None,
        device.manufacturer,
        device.model,
        observations,
    )
    .await;
    Ok(true)
}

fn ends_connection(
    kind: &crate::domain::CapabilityKind,
    value: &crate::domain::CapabilityValue,
) -> bool {
    kind == &crate::domain::CapabilityKind::MediaState
        && matches!(
            value,
            crate::domain::CapabilityValue::Text(value)
                if matches!(value.as_str(), "stop" | "stopped" | "idle")
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_terminal_transport_commands_release_a_renderer_connection() {
        use crate::domain::{CapabilityKind, CapabilityValue};
        assert!(ends_connection(
            &CapabilityKind::MediaState,
            &CapabilityValue::Text("stop".into())
        ));
        assert!(!ends_connection(
            &CapabilityKind::MediaState,
            &CapabilityValue::Text("pause".into())
        ));
        assert!(!ends_connection(
            &CapabilityKind::MediaVolume,
            &CapabilityValue::Number(0.0)
        ));
    }
}

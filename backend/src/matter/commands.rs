use matter_codec::Tag;
use matter_controller::{AttributePath, CommandPath, ImStatus, Node, Value};

use super::{MatterService, MatterServiceError};
use crate::domain::{CapabilityKind, CapabilityValue};

impl MatterService {
    pub async fn command(
        &self,
        address: &str,
        kind: CapabilityKind,
        value: CapabilityValue,
    ) -> Result<(), MatterServiceError> {
        let controller = self
            .controller
            .read()
            .await
            .clone()
            .ok_or(MatterServiceError::ControllerUnavailable)?;
        let node_id = parse_node_address(address).ok_or(MatterServiceError::UnsupportedCommand)?;
        let path = self
            .command_paths
            .read()
            .await
            .get(&command_key(address, &kind))
            .copied()
            .ok_or(MatterServiceError::UnsupportedCommand)?;
        let node = controller.node(node_id);
        execute(node, path, kind, value).await
    }
}

async fn execute(
    node: Node,
    path: AttributePath,
    kind: CapabilityKind,
    value: CapabilityValue,
) -> Result<(), MatterServiceError> {
    match (kind, value) {
        (CapabilityKind::Switch, CapabilityValue::Boolean(on)) => {
            let result = node
                .invoke(
                    CommandPath {
                        endpoint: path.endpoint,
                        cluster: 0x0006,
                        command: u32::from(on),
                    },
                    Value::Structure(Vec::new()),
                )
                .await
                .map_err(|error| MatterServiceError::Command(error.to_string()))?;
            ensure_invoke_success(result)
        }
        (CapabilityKind::Brightness, CapabilityValue::Number(percent)) => {
            let level = (percent.clamp(0.0, 100.0) * 254.0 / 100.0).round() as u64;
            let fields = Value::Structure(vec![
                (Tag::Context(0), Value::Uint(level)),
                (Tag::Context(1), Value::Null),
                (Tag::Context(2), Value::Uint(0)),
                (Tag::Context(3), Value::Uint(0)),
            ]);
            let result = node
                .invoke(
                    CommandPath {
                        endpoint: path.endpoint,
                        cluster: 0x0008,
                        command: 0x04,
                    },
                    fields,
                )
                .await
                .map_err(|error| MatterServiceError::Command(error.to_string()))?;
            ensure_invoke_success(result)
        }
        (CapabilityKind::Lock, CapabilityValue::Boolean(locked)) => {
            let result = node
                .invoke(
                    CommandPath {
                        endpoint: path.endpoint,
                        cluster: 0x0101,
                        command: if locked { 0x00 } else { 0x01 },
                    },
                    Value::Structure(Vec::new()),
                )
                .await
                .map_err(|error| MatterServiceError::Command(error.to_string()))?;
            ensure_invoke_success(result)
        }
        (CapabilityKind::TargetTemperature, CapabilityValue::Number(temperature)) => {
            let raw = (temperature * 100.0).round() as i64;
            let statuses = node
                .write(&[(path, Value::Int(raw))])
                .await
                .map_err(|error| MatterServiceError::Command(error.to_string()))?;
            if statuses
                .iter()
                .all(|(_, status)| matches!(status, ImStatus::Success))
            {
                Ok(())
            } else {
                Err(MatterServiceError::Command(format!(
                    "device rejected write: {statuses:?}"
                )))
            }
        }
        _ => Err(MatterServiceError::UnsupportedCommand),
    }
}

pub(super) fn command_key(address: &str, kind: &CapabilityKind) -> String {
    let kind = serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unknown".into());
    format!("{address}:{kind}")
}

fn parse_node_address(address: &str) -> Option<u64> {
    u64::from_str_radix(address.strip_prefix("matter:")?, 16).ok()
}

fn ensure_invoke_success(
    result: matter_controller::InvokeResult,
) -> Result<(), MatterServiceError> {
    match result {
        matter_controller::InvokeResult::Status(ImStatus::Success)
        | matter_controller::InvokeResult::Data { .. } => Ok(()),
        other => Err(MatterServiceError::Command(format!(
            "device rejected command: {other:?}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_canonical_matter_node_addresses() {
        assert_eq!(
            parse_node_address("matter:00000000DEADBEEF"),
            Some(0xDEAD_BEEF)
        );
        assert_eq!(parse_node_address("zigbee:DEADBEEF"), None);
        assert_eq!(parse_node_address("matter:not-hex"), None);
    }
}

use crate::{config::NutDeviceConfig, integrations::ObservedCapability};
use anyhow::{Context, Result};

mod protocol;
mod state;

#[derive(Debug, Clone)]
pub struct NutSnapshot {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub observations: Vec<ObservedCapability>,
}

pub fn address(id: &str) -> String {
    format!("nut:{id}")
}

pub async fn poll(target: &NutDeviceConfig, timeout_seconds: u64) -> Result<NutSnapshot> {
    tokio::time::timeout(
        std::time::Duration::from_secs(timeout_seconds),
        protocol::poll(target),
    )
    .await
    .context("NUT request timed out")?
}

pub async fn command(target: &NutDeviceConfig, timeout_seconds: u64, command: &str) -> Result<()> {
    tokio::time::timeout(
        std::time::Duration::from_secs(timeout_seconds),
        protocol::command(target, command),
    )
    .await
    .context("NUT command timed out")?
}

pub fn parse_address(address: &str) -> Result<&str> {
    address
        .strip_prefix("nut:")
        .filter(|value| !value.is_empty())
        .context("not a NUT device address")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_stable_and_protocol_scoped() {
        assert_eq!(address("rack-ups"), "nut:rack-ups");
        assert_eq!(parse_address("nut:rack-ups").expect("address"), "rack-ups");
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_stable_and_protocol_scoped() {
        assert_eq!(address("rack-ups"), "nut:rack-ups");
    }
}

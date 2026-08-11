use std::net::IpAddr;

use crate::integrations::ObservedCapability;

mod client;
mod codec;
mod discovery;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IppPrinter {
    pub id: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub host: IpAddr,
    pub port: u16,
    pub resource: String,
    pub secure: bool,
}

pub async fn discover(search_seconds: u64) -> anyhow::Result<Vec<IppPrinter>> {
    discovery::discover(search_seconds).await
}

pub async fn observe(
    config: &crate::config::IppConfig,
    printer: &IppPrinter,
) -> anyhow::Result<Vec<ObservedCapability>> {
    let attributes = client::get_printer_attributes(config, printer).await?;
    Ok(codec::observations(&attributes))
}

pub fn address(id: &str) -> String {
    let stable = uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_DNS, id.trim().as_bytes());
    format!("ipp:{stable}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printer_identity_is_stable_and_does_not_expose_mdns_names() {
        assert_eq!(address("urn:uuid:printer-1"), address("urn:uuid:printer-1"));
        assert_ne!(address("printer-1"), address("printer-2"));
        assert!(!address("printer-1").contains("printer-1"));
    }
}

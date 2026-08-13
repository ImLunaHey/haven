mod commands;
mod models;
mod observations;
mod requests;
mod runtime;
mod service;

pub(crate) use models::*;
pub(crate) use observations::observations;
pub(crate) use runtime::supervise;
pub(crate) use service::ControllerRequest;
pub(crate) use service::{AppleTvError, AppleTvService};

pub(crate) fn address(identifier: &str) -> String {
    format!("apple-tv:{}", identifier.trim().to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_identity_is_stable_and_protocol_scoped() {
        assert_eq!(address("AA:BB:CC"), "apple-tv:aa:bb:cc");
    }
}

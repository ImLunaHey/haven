mod community;
mod energy;
mod environment;
mod infrastructure;
mod media;
mod observability;
mod personal;
mod travel;
mod weather;

use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::capabilities::boolean;

pub(super) use community::parse_community;
pub(super) use energy::parse_energy;
pub(super) use environment::parse_environment;
pub(super) use infrastructure::parse_infrastructure;
pub(super) use media::parse_media;
pub(super) use observability::parse_observability;
pub(super) use personal::parse_personal;
pub(super) use travel::parse_travel;
pub(super) use weather::parse_weather;

pub(super) fn parse(kind: ServiceKind, value: &Value) -> Vec<ObservedCapability> {
    parse_weather(kind, value)
        .or_else(|| parse_environment(kind, value))
        .or_else(|| parse_energy(kind, value))
        .or_else(|| parse_personal(kind, value))
        .or_else(|| parse_travel(kind, value))
        .or_else(|| parse_community(kind, value))
        .or_else(|| parse_media(kind, value))
        .or_else(|| parse_infrastructure(kind, value))
        .or_else(|| parse_observability(kind, value))
        .unwrap_or_else(|| vec![boolean(CapabilityKind::Connectivity, true)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_representative_families() {
        let weather = parse(
            ServiceKind::MetNo,
            &serde_json::json!({"properties":{"timeseries":[]}}),
        );
        let media = parse(ServiceKind::Sonarr, &serde_json::json!({"version":"4.0"}));
        let energy = parse(
            ServiceKind::EnphaseEnvoy,
            &serde_json::json!({"power":1200}),
        );

        assert_eq!(weather.len(), 1);
        assert_eq!(media.len(), 2);
        assert_eq!(energy.len(), 2);
    }
}

use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::{capabilities::boolean, json_fallbacks::parse_environment_values};

pub(in crate::integrations::service_monitor) fn parse_energy(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    if !matches!(
        kind,
        ServiceKind::EnphaseEnvoy
            | ServiceKind::Fronius
            | ServiceKind::Solaredge
            | ServiceKind::Sma
            | ServiceKind::GrowattServer
            | ServiceKind::Powerwall
            | ServiceKind::TeslaWallConnector
            | ServiceKind::Wallbox
            | ServiceKind::VictronGx
            | ServiceKind::Homevolt
            | ServiceKind::Solax
            | ServiceKind::KostalPlenticore
            | ServiceKind::Apsystems
            | ServiceKind::Pvoutput
            | ServiceKind::Iotawatt
            | ServiceKind::Emoncms
            | ServiceKind::Youless
    ) {
        return None;
    }

    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    parse_environment_values(&mut output, value);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_power_and_energy_values() {
        let value = serde_json::json!({
            "production": {"power": 2150.0, "energy": 8.4}
        });

        let output = parse_energy(ServiceKind::EnphaseEnvoy, &value).unwrap();

        assert_eq!(output.len(), 3);
    }

    #[test]
    fn ignores_other_service_families() {
        assert!(parse_energy(ServiceKind::Airgradient, &Value::Null).is_none());
    }
}

use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::{capabilities::boolean, json_fallbacks::parse_environment_values};

pub(in crate::integrations::service_monitor) fn parse_environment(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    if !matches!(
        kind,
        ServiceKind::Homewizard
            | ServiceKind::Ecowitt
            | ServiceKind::Airgradient
            | ServiceKind::Airthings
            | ServiceKind::Purpleair
            | ServiceKind::AmbientStation
            | ServiceKind::Luftdaten
            | ServiceKind::AirvisualPro
            | ServiceKind::Awair
            | ServiceKind::Airly
            | ServiceKind::Co2signal
            | ServiceKind::Tibber
            | ServiceKind::Sense
            | ServiceKind::Smappee
            | ServiceKind::Flume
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
    fn parses_nested_air_quality_values() {
        let value = serde_json::json!({
            "measurements": {"temperature": 21.4, "humidity": 48, "co2": 612, "pm25": 4}
        });

        let output = parse_environment(ServiceKind::Airgradient, &value).unwrap();

        assert_eq!(output.len(), 5);
    }

    #[test]
    fn ignores_other_service_families() {
        assert!(parse_environment(ServiceKind::MetNo, &Value::Null).is_none());
    }
}

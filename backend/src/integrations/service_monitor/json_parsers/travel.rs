use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::{capabilities::boolean, json_fallbacks::parse_travel_values};

pub(in crate::integrations::service_monitor) fn parse_travel(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    if !matches!(
        kind,
        ServiceKind::WazeTravelTime
            | ServiceKind::GoogleTravelTime
            | ServiceKind::HereTravelTime
            | ServiceKind::SwissPublicTransport
            | ServiceKind::NederlandseSpoorwegen
            | ServiceKind::EnturPublicTransport
            | ServiceKind::TransportNsw
            | ServiceKind::UkTransport
            | ServiceKind::LondonUnderground
            | ServiceKind::Mta
            | ServiceKind::Rejseplanen
            | ServiceKind::Vasttrafik
            | ServiceKind::Rmvtransport
            | ServiceKind::Delijn
            | ServiceKind::Nmbs
            | ServiceKind::IrishRailTransport
            | ServiceKind::Citybikes
    ) {
        return None;
    }

    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    parse_travel_values(&mut output, value);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_duration_and_distance() {
        let value = serde_json::json!({"route": {"duration": 840, "distance": 6100}});

        let output = parse_travel(ServiceKind::WazeTravelTime, &value).unwrap();

        assert_eq!(output.len(), 3);
    }

    #[test]
    fn counts_collection_payloads_without_metrics() {
        let value = serde_json::json!([{"departure": "10:00"}, {"departure": "10:10"}]);

        let output = parse_travel(ServiceKind::UkTransport, &value).unwrap();

        assert_eq!(output.len(), 2);
    }
}

use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::{capabilities::boolean, json_fallbacks::parse_personal_values};

pub(in crate::integrations::service_monitor) fn parse_personal(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    if !matches!(
        kind,
        ServiceKind::Dropbox
            | ServiceKind::Onedrive
            | ServiceKind::OnedriveForBusiness
            | ServiceKind::GoogleDrive
            | ServiceKind::GoogleSheets
            | ServiceKind::GoogleTasks
            | ServiceKind::Todoist
            | ServiceKind::Mealie
            | ServiceKind::Tractive
            | ServiceKind::Notion
            | ServiceKind::GoogleMail
            | ServiceKind::Fitbit
            | ServiceKind::Withings
            | ServiceKind::Dexcom
            | ServiceKind::Monzo
            | ServiceKind::Starlingbank
            | ServiceKind::Nextdns
            | ServiceKind::Duckdns
    ) {
        return None;
    }

    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    parse_personal_values(&mut output, value);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_personal_service_identity_and_quota() {
        let value = serde_json::json!({"account": {"display_name": "Haven", "used": 2048}});

        let output = parse_personal(ServiceKind::Dropbox, &value).unwrap();

        assert_eq!(output.len(), 3);
    }

    #[test]
    fn ignores_other_service_families() {
        assert!(parse_personal(ServiceKind::MetNo, &Value::Null).is_none());
    }
}

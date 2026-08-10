use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::capabilities::{boolean, push_number, push_text, text};

pub(in crate::integrations::service_monitor) fn parse_media(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    use ServiceKind::*;

    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    match kind {
        Sonarr | Radarr | Lidarr => parse_servarr(&mut output, value),
        Sabnzbd => parse_sabnzbd(&mut output, value),
        Tautulli => parse_tautulli(&mut output, value),
        Octoprint => parse_octoprint(&mut output, value),
        Immich => parse_immich(&mut output, value),
        Emby => {
            push_text(&mut output, value, &["/ServerName"], CapabilityKind::Text);
            push_text(
                &mut output,
                value,
                &["/Version"],
                CapabilityKind::SettingsRevision,
            );
        }
        Seerr | Ombi => push_text(
            &mut output,
            value,
            &["/version", "/versionString"],
            CapabilityKind::Text,
        ),
        PaperlessNgx => push_number(
            &mut output,
            value,
            &["/documents_total", "/documents_inbox"],
            CapabilityKind::Count,
            None,
        ),
        Volumio => push_text(
            &mut output,
            value,
            &["/systemversion", "/version"],
            CapabilityKind::Text,
        ),
        Owntone => parse_owntone(&mut output, value),
        Plex => {}
        _ => return None,
    }
    Some(output)
}

fn parse_servarr(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(output, value, &["/version"], CapabilityKind::Text);
    push_text(output, value, &["/branch"], CapabilityKind::Enumeration);
}

fn parse_sabnzbd(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(
        output,
        value,
        &["/queue/status"],
        CapabilityKind::Enumeration,
    );
    push_number(
        output,
        value,
        &["/queue/noofslots"],
        CapabilityKind::Count,
        None,
    );
    push_number(
        output,
        value,
        &["/queue/kbpersec"],
        CapabilityKind::DataRate,
        Some("kB/s"),
    );
}

fn parse_tautulli(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_number(
        output,
        value,
        &["/response/data/stream_count"],
        CapabilityKind::Count,
        None,
    );
    push_number(
        output,
        value,
        &["/response/data/total_bandwidth"],
        CapabilityKind::DataRate,
        Some("kb/s"),
    );
}

fn parse_octoprint(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(output, value, &["/server"], CapabilityKind::Text);
    push_text(output, value, &["/api"], CapabilityKind::SettingsRevision);
}

fn parse_immich(output: &mut Vec<ObservedCapability>, value: &Value) {
    let version = ["major", "minor", "patch"]
        .iter()
        .filter_map(|key| value.get(key)?.as_u64())
        .map(|part| part.to_string())
        .collect::<Vec<_>>();
    if version.len() == 3 {
        output.push(text(CapabilityKind::Text, version.join(".")));
    }
}

fn parse_owntone(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(
        output,
        value,
        &["/library_name", "/name"],
        CapabilityKind::Text,
    );
    push_text(
        output,
        value,
        &["/version"],
        CapabilityKind::SettingsRevision,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_servarr_and_queue_payloads() {
        let servarr = serde_json::json!({"version":"4.0.1","branch":"main"});
        assert_eq!(parse_media(ServiceKind::Sonarr, &servarr).unwrap().len(), 3);

        let queue =
            serde_json::json!({"queue":{"status":"Downloading","noofslots":2,"kbpersec":128.0}});
        assert_eq!(parse_media(ServiceKind::Sabnzbd, &queue).unwrap().len(), 4);
    }

    #[test]
    fn builds_immich_semantic_version() {
        let value = serde_json::json!({"major":1,"minor":132,"patch":3});
        let output = parse_media(ServiceKind::Immich, &value).unwrap();
        assert_eq!(output.len(), 2);
    }
}

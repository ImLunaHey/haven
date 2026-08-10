use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::capabilities::{boolean, number, push_number, push_text};

pub(in crate::integrations::service_monitor) fn parse_observability(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    use ServiceKind::*;

    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    match kind {
        UptimeKuma | Qbittorrent => {}
        UptimeRobot => push_number(
            &mut output,
            value,
            &["/account/monitor_limit"],
            CapabilityKind::Count,
            None,
        ),
        Prometheus => parse_prometheus(&mut output, value),
        Influxdb => parse_influxdb(&mut output, value),
        Sentry => push_text(&mut output, value, &["/version"], CapabilityKind::Text),
        Cloudflare => parse_cloudflare(&mut output, value),
        Tailscale => {
            if let Some(devices) = value.pointer("/devices").and_then(Value::as_array) {
                output.push(number(CapabilityKind::Count, devices.len() as f64, None));
            }
        }
        Opnsense => push_text(
            &mut output,
            value,
            &["/status"],
            CapabilityKind::Enumeration,
        ),
        Syncthing => parse_syncthing(&mut output, value),
        _ => return None,
    }
    Some(output)
}

fn parse_prometheus(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(output, value, &["/data/version"], CapabilityKind::Text);
    push_text(
        output,
        value,
        &["/data/revision"],
        CapabilityKind::SettingsRevision,
    );
}

fn parse_influxdb(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(output, value, &["/status"], CapabilityKind::Enumeration);
    push_text(output, value, &["/version"], CapabilityKind::Text);
}

fn parse_cloudflare(output: &mut Vec<ObservedCapability>, value: &Value) {
    let success = value
        .pointer("/success")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    output.push(boolean(CapabilityKind::Problem, !success));
    push_text(
        output,
        value,
        &["/result/status"],
        CapabilityKind::Enumeration,
    );
}

fn parse_syncthing(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(output, value, &["/myID"], CapabilityKind::Text);
    push_number(
        output,
        value,
        &["/uptime"],
        CapabilityKind::Uptime,
        Some("s"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_monitoring_versions_and_device_counts() {
        let prometheus = serde_json::json!({"data":{"version":"3.5.0","revision":"abc"}});
        assert_eq!(
            parse_observability(ServiceKind::Prometheus, &prometheus)
                .unwrap()
                .len(),
            3
        );

        let tailscale = serde_json::json!({"devices":[{}, {}]});
        assert_eq!(
            parse_observability(ServiceKind::Tailscale, &tailscale)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn maps_cloudflare_failures_to_problem_state() {
        let value = serde_json::json!({"success":false,"result":{"status":"degraded"}});
        let output = parse_observability(ServiceKind::Cloudflare, &value).unwrap();
        assert_eq!(output.len(), 3);
    }
}

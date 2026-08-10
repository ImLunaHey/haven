use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::capabilities::{boolean, push_number, push_text};

pub(in crate::integrations::service_monitor) fn parse_infrastructure(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    use ServiceKind::*;

    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    match kind {
        Nextcloud => parse_nextcloud(&mut output, value),
        Proxmoxve => parse_version_pair(&mut output, value, "/data/version", "/data/release"),
        Portainer => {
            push_text(&mut output, value, &["/Version"], CapabilityKind::Text);
            push_number(
                &mut output,
                value,
                &["/InstanceID"],
                CapabilityKind::Count,
                None,
            );
        }
        Glances => parse_glances(&mut output, value),
        PiHole => parse_pihole(&mut output, value),
        Adguard => parse_adguard(&mut output, value),
        Github | GitlabCi => parse_source_control(&mut output, value),
        _ => return None,
    }
    Some(output)
}

fn parse_nextcloud(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(output, value, &["/versionstring"], CapabilityKind::Text);
    if let Some(maintenance) = value.pointer("/maintenance").and_then(Value::as_bool) {
        output.push(boolean(CapabilityKind::Problem, maintenance));
    }
}

fn parse_version_pair(
    output: &mut Vec<ObservedCapability>,
    value: &Value,
    version: &str,
    release: &str,
) {
    push_text(output, value, &[version], CapabilityKind::Text);
    push_text(output, value, &[release], CapabilityKind::SettingsRevision);
}

fn parse_glances(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(
        output,
        value,
        &["/system/hr_name", "/system/os_name"],
        CapabilityKind::Text,
    );
    for (pointer, kind, unit) in [
        ("/uptime/seconds", CapabilityKind::Uptime, Some("s")),
        ("/cpu/total", CapabilityKind::CpuUsage, Some("%")),
        ("/mem/percent", CapabilityKind::MemoryUsage, Some("%")),
    ] {
        push_number(output, value, &[pointer], kind, unit);
    }
}

fn parse_pihole(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(output, value, &["/status"], CapabilityKind::Enumeration);
    push_number(
        output,
        value,
        &["/dns_queries_today"],
        CapabilityKind::Count,
        None,
    );
    push_number(
        output,
        value,
        &["/ads_percentage_today"],
        CapabilityKind::LoadPercentage,
        Some("%"),
    );
}

fn parse_adguard(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_number(
        output,
        value,
        &["/num_dns_queries"],
        CapabilityKind::Count,
        None,
    );
    push_number(
        output,
        value,
        &["/num_blocked_filtering"],
        CapabilityKind::LoadAverage,
        None,
    );
}

fn parse_source_control(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_text(
        output,
        value,
        &["/name", "/path_with_namespace"],
        CapabilityKind::Text,
    );
    push_number(
        output,
        value,
        &["/open_issues_count", "/open_issues"],
        CapabilityKind::Count,
        None,
    );
    push_text(
        output,
        value,
        &["/updated_at", "/last_activity_at"],
        CapabilityKind::Timestamp,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_host_and_dns_health() {
        let glances = serde_json::json!({"system":{"hr_name":"server"},"uptime":{"seconds":123},"cpu":{"total":18},"mem":{"percent":42}});
        assert_eq!(
            parse_infrastructure(ServiceKind::Glances, &glances)
                .unwrap()
                .len(),
            5
        );

        let pihole = serde_json::json!({"status":"enabled","dns_queries_today":120,"ads_percentage_today":35.0});
        assert_eq!(
            parse_infrastructure(ServiceKind::PiHole, &pihole)
                .unwrap()
                .len(),
            4
        );
    }

    #[test]
    fn exposes_nextcloud_maintenance_as_a_problem() {
        let value = serde_json::json!({"versionstring":"31.0.0","maintenance":true});
        let output = parse_infrastructure(ServiceKind::Nextcloud, &value).unwrap();
        assert_eq!(output.len(), 3);
    }
}

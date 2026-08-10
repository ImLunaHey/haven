use crate::{domain::CapabilityKind, integrations::ObservedCapability};

use super::capabilities::{boolean, number, text};

pub(super) fn parse_metrics(body: &str) -> Vec<ObservedCapability> {
    let mut result = vec![boolean(CapabilityKind::Connectivity, true)];
    let mut up = 0_f64;
    let mut down = 0_f64;
    for line in body.lines().filter(|line| !line.starts_with('#')) {
        let Some((metric, raw_value)) = line.rsplit_once(' ') else {
            continue;
        };
        let Ok(value) = raw_value.trim().parse::<f64>() else {
            continue;
        };
        if metric.starts_with("monitor_status") {
            if value > 0.0 {
                up += 1.0;
            } else {
                down += 1.0;
            }
        }
    }
    result.push(number(CapabilityKind::Count, up, None));
    result.push(boolean(CapabilityKind::Problem, down > 0.0));
    result
}

pub(super) fn parse_plex(body: &str) -> Vec<ObservedCapability> {
    let mut result = vec![boolean(CapabilityKind::Connectivity, true)];
    for (attribute, kind) in [
        ("version", CapabilityKind::Text),
        ("claimed", CapabilityKind::Enumeration),
    ] {
        if let Some(start) = body.find(&format!("{attribute}=\"")) {
            let value = &body[start + attribute.len() + 2..];
            if let Some(end) = value.find('"') {
                result.push(text(kind, value[..end].to_owned()));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::CapabilityValue;

    #[test]
    fn parses_monitor_metrics_into_availability_counts() {
        let observations = parse_metrics(
            "monitor_status{monitor_name=\"Haven\"} 1\nmonitor_status{monitor_name=\"NAS\"} 0\n",
        );
        assert_eq!(observations.len(), 3);
        assert_eq!(observations[1].value, CapabilityValue::Number(1.0));
        assert_eq!(observations[2].value, CapabilityValue::Boolean(true));
    }

    #[test]
    fn parses_plex_identity_attributes() {
        let observations = parse_plex(r#"<MediaContainer version="1.41.3" claimed="1"/>"#);
        assert_eq!(observations.len(), 3);
        assert_eq!(
            observations[1].value,
            CapabilityValue::Text("1.41.3".into())
        );
    }
}

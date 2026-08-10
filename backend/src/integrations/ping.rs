use crate::{
    config::PingTargetConfig,
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result};
use std::time::Duration;
use tokio::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub struct PingResult {
    pub reachable: bool,
    pub latency_ms: Option<f64>,
}

pub async fn probe(target: &PingTargetConfig, timeout: Duration) -> Result<PingResult> {
    let mut command = Command::new("ping");
    command.arg("-n").arg("-c").arg("1");
    #[cfg(target_os = "macos")]
    command.arg("-W").arg(
        timeout
            .as_millis()
            .clamp(1, u128::from(u32::MAX))
            .to_string(),
    );
    #[cfg(not(target_os = "macos"))]
    command.arg("-W").arg(timeout.as_secs().max(1).to_string());
    command.arg(&target.address).kill_on_drop(true);

    let output = tokio::time::timeout(timeout + Duration::from_secs(1), command.output()).await;
    let output = match output {
        Ok(output) => output.context("could not run the system ping utility")?,
        Err(_) => {
            return Ok(PingResult {
                reachable: false,
                latency_ms: None,
            });
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(PingResult {
        reachable: output.status.success(),
        latency_ms: parse_latency_ms(&stdout),
    })
}

pub fn observations(result: &PingResult) -> Vec<ObservedCapability> {
    let mut observations = vec![ObservedCapability {
        name: None,
        kind: CapabilityKind::Connectivity,
        value: CapabilityValue::Boolean(result.reachable),
        unit: None,
        writable: false,
        options: vec![],
    }];
    if let Some(latency) = result.latency_ms {
        observations.push(ObservedCapability {
            name: None,
            kind: CapabilityKind::Duration,
            value: CapabilityValue::Number(latency),
            unit: Some("ms".into()),
            writable: false,
            options: vec![],
        });
    }
    observations
}

fn parse_latency_ms(output: &str) -> Option<f64> {
    let marker = output.find("time=").or_else(|| output.find("time<"))?;
    let value = output.get(marker + 5..)?.split_whitespace().next()?;
    value.trim_end_matches("ms").parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_linux_and_macos_latency() {
        assert_eq!(
            parse_latency_ms("64 bytes from host: icmp_seq=1 ttl=64 time=0.062 ms"),
            Some(0.062)
        );
        assert_eq!(
            parse_latency_ms("64 bytes from host: icmp_seq=0 ttl=64 time=12.345 ms"),
            Some(12.345)
        );
    }

    #[test]
    fn unreachable_result_only_reports_connectivity() {
        let values = observations(&PingResult {
            reachable: false,
            latency_ms: None,
        });
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].kind, CapabilityKind::Connectivity);
        assert_eq!(values[0].value, CapabilityValue::Boolean(false));
    }
}

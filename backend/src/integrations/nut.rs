use crate::{
    config::NutDeviceConfig,
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result, bail, ensure};
use std::collections::HashMap;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
};

const MAX_LINES: usize = 1024;
const MAX_LINE_BYTES: usize = 8192;

#[derive(Debug, Clone)]
pub struct NutSnapshot {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub observations: Vec<ObservedCapability>,
}

pub fn address(id: &str) -> String {
    format!("nut:{id}")
}

fn unquote(value: &str) -> Option<String> {
    let value = value.strip_prefix('"')?.strip_suffix('"')?;
    let mut result = String::with_capacity(value.len());
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            result.push(character);
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else {
            result.push(character);
        }
    }
    (!escaped).then_some(result)
}

fn parse_variables(lines: &[String], ups: &str) -> Result<HashMap<String, String>> {
    let mut variables = HashMap::new();
    for line in lines {
        let Some(rest) = line.strip_prefix("VAR ") else {
            continue;
        };
        let mut parts = rest.splitn(3, ' ');
        if parts.next() != Some(ups) {
            continue;
        }
        let key = parts.next().context("NUT variable name was missing")?;
        let value = unquote(parts.next().context("NUT variable value was missing")?)
            .context("NUT variable value was not quoted correctly")?;
        variables.insert(key.to_owned(), value);
    }
    ensure!(!variables.is_empty(), "NUT returned no variables for {ups}");
    Ok(variables)
}

fn number(
    variables: &HashMap<String, String>,
    key: &str,
    kind: CapabilityKind,
    unit: &str,
) -> Option<ObservedCapability> {
    let value = variables.get(key)?.parse::<f64>().ok()?;
    value.is_finite().then_some(ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
        writable: false,
        options: vec![],
    })
}

fn observations(variables: &HashMap<String, String>) -> Vec<ObservedCapability> {
    let status = variables
        .get("ups.status")
        .map(|value| value.split_whitespace().collect::<Vec<_>>())
        .unwrap_or_default();
    let status_text = status
        .iter()
        .map(|status| match *status {
            "OL" => "online",
            "OB" => "on battery",
            "LB" => "low battery",
            "RB" => "replace battery",
            "CHRG" => "charging",
            "DISCHRG" => "discharging",
            "BYPASS" => "bypass",
            "OFF" => "offline",
            "OVER" => "overloaded",
            "FSD" => "forced shutdown",
            "ALARM" => "alarm",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(", ");
    let mut values = Vec::new();
    if !status_text.is_empty() {
        values.push(ObservedCapability {
            name: None,
            kind: CapabilityKind::Enumeration,
            value: CapabilityValue::Text(status_text),
            unit: None,
            writable: false,
            options: vec![],
        });
    }
    values.extend([
        ObservedCapability {
            name: None,
            kind: CapabilityKind::Connectivity,
            value: CapabilityValue::Boolean(true),
            unit: None,
            writable: false,
            options: vec![],
        },
        ObservedCapability {
            name: None,
            kind: CapabilityKind::BatteryLow,
            value: CapabilityValue::Boolean(status.contains(&"LB")),
            unit: None,
            writable: false,
            options: vec![],
        },
        ObservedCapability {
            name: None,
            kind: CapabilityKind::BatteryCharging,
            value: CapabilityValue::Boolean(status.contains(&"CHRG")),
            unit: None,
            writable: false,
            options: vec![],
        },
        ObservedCapability {
            name: None,
            kind: CapabilityKind::PowerDetected,
            value: CapabilityValue::Boolean(status.contains(&"OL")),
            unit: None,
            writable: false,
            options: vec![],
        },
        ObservedCapability {
            name: None,
            kind: CapabilityKind::Problem,
            value: CapabilityValue::Boolean(
                status
                    .iter()
                    .any(|value| matches!(*value, "RB" | "OVER" | "FSD" | "ALARM")),
            ),
            unit: None,
            writable: false,
            options: vec![],
        },
    ]);
    values.extend(
        [
            number(variables, "battery.charge", CapabilityKind::Battery, "%"),
            number(variables, "battery.runtime", CapabilityKind::Duration, "s"),
            number(variables, "battery.voltage", CapabilityKind::Voltage, "V"),
            number(variables, "battery.current", CapabilityKind::Current, "A"),
            number(variables, "ups.load", CapabilityKind::LoadPercentage, "%"),
            number(variables, "ups.realpower", CapabilityKind::Power, "W"),
            number(variables, "ups.power", CapabilityKind::ApparentPower, "VA"),
            number(variables, "input.voltage", CapabilityKind::Voltage, "V"),
            number(
                variables,
                "input.frequency",
                CapabilityKind::Frequency,
                "Hz",
            ),
            number(
                variables,
                "ups.temperature",
                CapabilityKind::Temperature,
                "°C",
            ),
        ]
        .into_iter()
        .flatten(),
    );
    let mut seen = std::collections::HashSet::new();
    values.retain(|observation| {
        let key = serde_json::to_string(&observation.kind).unwrap_or_default();
        seen.insert(key)
    });
    values
}

async fn poll_inner(target: &NutDeviceConfig) -> Result<NutSnapshot> {
    let mut stream = TcpStream::connect((&*target.host, target.port))
        .await
        .with_context(|| {
            format!(
                "could not connect to NUT at {}:{}",
                target.host, target.port
            )
        })?;
    if !target.username.is_empty() {
        stream
            .write_all(
                format!(
                    "USERNAME {}\nPASSWORD {}\n",
                    target.username, target.password
                )
                .as_bytes(),
            )
            .await
            .context("could not authenticate to NUT")?;
    }
    stream
        .write_all(format!("LIST VAR {}\n", target.ups).as_bytes())
        .await
        .context("could not request NUT variables")?;
    let mut reader = BufReader::new(stream);
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        let length = reader
            .read_line(&mut line)
            .await
            .context("could not read NUT response")?;
        ensure!(
            length > 0,
            "NUT closed the connection before ending its list"
        );
        ensure!(length <= MAX_LINE_BYTES, "NUT response line was too long");
        let line = line.trim_end_matches(['\r', '\n']).to_owned();
        if line.starts_with("ERR ") {
            bail!("NUT returned {line}");
        }
        let complete = line == format!("END LIST VAR {}", target.ups);
        lines.push(line);
        ensure!(lines.len() <= MAX_LINES, "NUT response had too many lines");
        if complete {
            break;
        }
    }
    let variables = parse_variables(&lines, &target.ups)?;
    Ok(NutSnapshot {
        manufacturer: variables.get("device.mfr").cloned(),
        model: variables.get("device.model").cloned(),
        observations: observations(&variables),
    })
}

pub async fn poll(target: &NutDeviceConfig, timeout_seconds: u64) -> Result<NutSnapshot> {
    tokio::time::timeout(
        std::time::Duration::from_secs(timeout_seconds),
        poll_inner(target),
    )
    .await
    .context("NUT request timed out")?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{io::AsyncBufReadExt, net::TcpListener};

    #[test]
    fn maps_core_ups_values_to_typed_capabilities() {
        let variables = HashMap::from([
            ("ups.status".into(), "OB LB DISCHRG".into()),
            ("battery.charge".into(), "18".into()),
            ("battery.runtime".into(), "420".into()),
            ("ups.realpower".into(), "310".into()),
        ]);
        let values = observations(&variables);
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Battery
                    && value.value == CapabilityValue::Number(18.0))
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::BatteryLow
                    && value.value == CapabilityValue::Boolean(true))
        );
        assert!(
            values
                .iter()
                .any(|value| value.kind == CapabilityKind::Problem
                    && value.value == CapabilityValue::Boolean(false))
        );
    }

    #[tokio::test]
    async fn speaks_the_nut_list_protocol_with_authentication() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind NUT test");
        let address = listener.local_addr().expect("NUT test address");
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("NUT connection");
            let mut reader = BufReader::new(stream);
            let mut request = String::new();
            while !request.ends_with("LIST VAR main\n") {
                let read = reader
                    .read_line(&mut request)
                    .await
                    .expect("read NUT request");
                assert!(read > 0, "NUT client closed before completing its request");
            }
            assert_eq!(request, "USERNAME haven\nPASSWORD secret\nLIST VAR main\n");
            reader.get_mut().write_all(b"OK\nOK\nBEGIN LIST VAR main\nVAR main device.mfr \"APC\"\nVAR main device.model \"Smart-UPS\"\nVAR main ups.status \"OL CHRG\"\nVAR main battery.charge \"100\"\nEND LIST VAR main\n")
                .await.expect("write NUT response");
        });
        let target = NutDeviceConfig {
            id: "rack".into(),
            name: "Rack UPS".into(),
            host: address.ip().to_string(),
            port: address.port(),
            ups: "main".into(),
            username: "haven".into(),
            password: "secret".into(),
        };
        let snapshot = poll(&target, 2).await.expect("NUT snapshot");
        assert_eq!(snapshot.manufacturer.as_deref(), Some("APC"));
        assert_eq!(snapshot.model.as_deref(), Some("Smart-UPS"));
        assert!(
            snapshot
                .observations
                .iter()
                .any(|value| value.kind == CapabilityKind::PowerDetected
                    && value.value == CapabilityValue::Boolean(true))
        );
        server.await.expect("NUT server");
    }
}

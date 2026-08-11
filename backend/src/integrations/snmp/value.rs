use crate::{
    config::{SnmpCapabilityConfig, SnmpValueType, SnmpWriteType},
    domain::CapabilityValue,
};
use anyhow::{Context, Result, bail, ensure};
use async_snmp::Value;
use bytes::Bytes;
use std::net::Ipv4Addr;

pub(super) fn decode(value: &Value, config: &SnmpCapabilityConfig) -> Result<CapabilityValue> {
    ensure!(
        !value.is_exception(),
        "SNMP agent returned an exception value"
    );
    match config.value_type {
        SnmpValueType::Number => {
            let raw = numeric(value).context("SNMP value was not numeric")?;
            let value = raw.mul_add(config.scale, config.offset);
            ensure!(value.is_finite(), "SNMP numeric transform was not finite");
            Ok(CapabilityValue::Number(value))
        }
        SnmpValueType::Boolean => {
            let raw = canonical(value)?;
            match (config.true_value.as_deref(), config.false_value.as_deref()) {
                (Some(expected), _) if raw == expected => Ok(CapabilityValue::Boolean(true)),
                (_, Some(expected)) if raw == expected => Ok(CapabilityValue::Boolean(false)),
                _ => bail!("SNMP boolean value {raw:?} did not match its configured mapping"),
            }
        }
        SnmpValueType::Text => {
            let text = canonical(value)?;
            ensure!(
                config.options.is_empty() || config.options.contains(&text),
                "SNMP text value was not one of the configured options"
            );
            Ok(CapabilityValue::Text(text))
        }
    }
}

pub(super) fn encode(value: &CapabilityValue, config: &SnmpCapabilityConfig) -> Result<Value> {
    let command = config
        .command
        .as_ref()
        .context("SNMP capability is read-only")?;
    let raw = match (value, config.value_type) {
        (CapabilityValue::Boolean(value), SnmpValueType::Boolean) => if *value {
            command.true_value.as_deref()
        } else {
            command.false_value.as_deref()
        }
        .context("SNMP boolean command mapping is incomplete")?
        .to_owned(),
        (CapabilityValue::Number(value), SnmpValueType::Number) => {
            ensure!(value.is_finite(), "SNMP command value must be finite");
            let raw = (*value - config.offset) / config.scale;
            ensure!(
                raw.is_finite(),
                "SNMP inverse numeric transform was not finite"
            );
            raw.to_string()
        }
        (CapabilityValue::Text(value), SnmpValueType::Text) => value.clone(),
        _ => bail!("SNMP command value does not match the configured capability type"),
    };
    match command.value_type {
        SnmpWriteType::Integer => {
            let parsed = parse_integral::<i32>(&raw).context("SNMP INTEGER command was invalid")?;
            Ok(Value::Integer(parsed))
        }
        SnmpWriteType::Integer32 => {
            let parsed =
                parse_integral::<i32>(&raw).context("SNMP Integer32 command was invalid")?;
            Ok(Value::Integer(parsed))
        }
        SnmpWriteType::Unsigned32 => {
            let parsed =
                parse_integral::<u32>(&raw).context("SNMP Unsigned32 command was invalid")?;
            Ok(Value::UInteger32(parsed))
        }
        SnmpWriteType::Counter32 => Ok(Value::Counter32(
            parse_integral::<u32>(&raw).context("SNMP Counter32 command was invalid")?,
        )),
        SnmpWriteType::Counter64 => Ok(Value::Counter64(
            parse_integral::<u64>(&raw).context("SNMP Counter64 command was invalid")?,
        )),
        SnmpWriteType::Gauge32 => Ok(Value::Gauge32(
            parse_integral::<u32>(&raw).context("SNMP Gauge32 command was invalid")?,
        )),
        SnmpWriteType::TimeTicks => Ok(Value::TimeTicks(
            parse_integral::<u32>(&raw).context("SNMP TimeTicks command was invalid")?,
        )),
        SnmpWriteType::IpAddress => Ok(Value::IpAddress(
            raw.parse::<Ipv4Addr>()
                .context("SNMP IpAddress command was invalid")?
                .octets(),
        )),
        SnmpWriteType::ObjectIdentifier => {
            let oid = async_snmp::Oid::parse(&raw)
                .context("SNMP ObjectIdentifier command was invalid")?;
            oid.validate()
                .context("SNMP ObjectIdentifier command arcs were invalid")?;
            Ok(Value::ObjectIdentifier(oid))
        }
        SnmpWriteType::OctetString => Ok(Value::OctetString(Bytes::from(raw))),
        SnmpWriteType::Opaque => Ok(Value::Opaque(Bytes::from(raw))),
    }
}

fn parse_integral<T>(value: &str) -> Result<T>
where
    T: TryFrom<i128>,
    T::Error: std::error::Error + Send + Sync + 'static,
{
    let number = value.parse::<f64>().context("value was not numeric")?;
    ensure!(number.is_finite(), "value was not finite");
    let rounded = number.round();
    ensure!(
        (number - rounded).abs() <= f64::EPSILON * number.abs().max(1.0),
        "value was not an integer"
    );
    let integer = format!("{rounded:.0}")
        .parse::<i128>()
        .context("integer exceeded the supported range")?;
    T::try_from(integer).context("integer exceeded the SNMP type range")
}

fn numeric(value: &Value) -> Option<f64> {
    match value {
        Value::Integer(value) => Some(f64::from(*value)),
        Value::Counter32(value)
        | Value::Gauge32(value)
        | Value::UInteger32(value)
        | Value::TimeTicks(value) => Some(f64::from(*value)),
        Value::Counter64(value) => Some(*value as f64),
        Value::OctetString(value) => std::str::from_utf8(value).ok()?.trim().parse().ok(),
        _ => None,
    }
}

fn canonical(value: &Value) -> Result<String> {
    match value {
        Value::Integer(value) => Ok(value.to_string()),
        Value::Counter32(value)
        | Value::Gauge32(value)
        | Value::UInteger32(value)
        | Value::TimeTicks(value) => Ok(value.to_string()),
        Value::Counter64(value) => Ok(value.to_string()),
        Value::OctetString(value) | Value::Opaque(value) | Value::Nsap(value) => {
            String::from_utf8(value.to_vec()).context("SNMP byte value was not UTF-8")
        }
        Value::ObjectIdentifier(value) => Ok(value.to_string()),
        Value::IpAddress(value) => Ok(value.map(|octet| octet.to_string()).join(".")),
        Value::Null => Ok(String::new()),
        _ => bail!("SNMP value cannot be represented as text"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::SnmpCommandConfig, domain::CapabilityKind};

    fn capability(value_type: SnmpValueType) -> SnmpCapabilityConfig {
        SnmpCapabilityConfig {
            name: "Reading".into(),
            kind: CapabilityKind::Raw,
            oid: "1.3.6.1.4.1.9999.1.0".into(),
            value_type,
            unit: None,
            scale: 0.1,
            offset: -5.0,
            true_value: None,
            false_value: None,
            options: vec![],
            command: None,
        }
    }

    #[test]
    fn decodes_numeric_transforms_and_boolean_mappings() {
        assert_eq!(
            decode(&Value::Gauge32(250), &capability(SnmpValueType::Number)).expect("number"),
            CapabilityValue::Number(20.0)
        );
        let mut boolean = capability(SnmpValueType::Boolean);
        boolean.true_value = Some("1".into());
        boolean.false_value = Some("2".into());
        assert_eq!(
            decode(&Value::Integer(1), &boolean).expect("boolean"),
            CapabilityValue::Boolean(true)
        );
    }

    #[test]
    fn encodes_set_values_with_inverse_transform() {
        let mut number = capability(SnmpValueType::Number);
        number.command = Some(SnmpCommandConfig {
            oid: None,
            value_type: SnmpWriteType::Integer,
            true_value: None,
            false_value: None,
        });
        assert_eq!(
            encode(&CapabilityValue::Number(20.0), &number).expect("integer SET"),
            Value::Integer(250)
        );
    }

    #[test]
    fn encodes_every_rfc1902_set_wire_type() {
        let cases = [
            (SnmpWriteType::Integer32, "-2", Value::Integer(-2)),
            (SnmpWriteType::Unsigned32, "2", Value::UInteger32(2)),
            (SnmpWriteType::Counter32, "3", Value::Counter32(3)),
            (SnmpWriteType::Counter64, "4", Value::Counter64(4)),
            (SnmpWriteType::Gauge32, "5", Value::Gauge32(5)),
            (SnmpWriteType::TimeTicks, "6", Value::TimeTicks(6)),
            (
                SnmpWriteType::IpAddress,
                "10.0.0.1",
                Value::IpAddress([10, 0, 0, 1]),
            ),
            (
                SnmpWriteType::ObjectIdentifier,
                "1.3.6.1.2.1",
                Value::ObjectIdentifier(async_snmp::oid!(1, 3, 6, 1, 2, 1)),
            ),
            (
                SnmpWriteType::OctetString,
                "ready",
                Value::OctetString(Bytes::from_static(b"ready")),
            ),
            (
                SnmpWriteType::Opaque,
                "ready",
                Value::Opaque(Bytes::from_static(b"ready")),
            ),
        ];
        for (wire_type, raw, expected) in cases {
            let mut text = capability(SnmpValueType::Text);
            text.command = Some(SnmpCommandConfig {
                oid: None,
                value_type: wire_type,
                true_value: None,
                false_value: None,
            });
            assert_eq!(
                encode(&CapabilityValue::Text(raw.into()), &text).expect("encode wire type"),
                expected
            );
        }
    }
}

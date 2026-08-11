use crate::{
    config::SnmpTrackerConfig,
    integrations::wake_on_lan::{normalise_mac, parse_mac},
};
use anyhow::{Context, Result};
use async_snmp::{Client, Oid, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnmpPresenceObservation {
    pub id: String,
    pub name: String,
    pub present: bool,
}

pub(super) async fn poll(
    client: &Client,
    tracker: &SnmpTrackerConfig,
) -> Result<SnmpPresenceObservation> {
    let base_oid = Oid::parse(&tracker.base_oid).context("invalid SNMP tracker base OID")?;
    let values = client
        .walk(base_oid)
        .context("could not start SNMP MAC-table walk")?
        .collect()
        .await
        .with_context(|| format!("SNMP MAC-table walk failed for tracker {}", tracker.id))?;
    let target = normalise_mac(&tracker.mac);
    let present = values
        .iter()
        .filter_map(|varbind| mac_value(&varbind.value))
        .any(|mac| mac == target);
    Ok(SnmpPresenceObservation {
        id: tracker.id.clone(),
        name: tracker.name.clone(),
        present,
    })
}

fn mac_value(value: &Value) -> Option<String> {
    let bytes = match value {
        Value::OctetString(bytes) | Value::Opaque(bytes) | Value::Nsap(bytes)
            if bytes.len() == 6 =>
        {
            <[u8; 6]>::try_from(bytes.as_ref()).ok()
        }
        Value::OctetString(bytes) | Value::Opaque(bytes) | Value::Nsap(bytes) => {
            let text = std::str::from_utf8(bytes).ok()?.trim();
            parse_mac(text)
        }
        _ => None,
    }?;
    Some(
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .join(":"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    #[test]
    fn recognises_binary_and_textual_mac_table_values() {
        assert_eq!(
            mac_value(&Value::OctetString(Bytes::from_static(&[
                0x00, 0x11, 0x22, 0xaa, 0xbb, 0xcc,
            ]))),
            Some("00:11:22:aa:bb:cc".into())
        );
        assert_eq!(
            mac_value(&Value::OctetString(Bytes::from_static(
                b"00-11-22-AA-BB-CC"
            ))),
            Some("00:11:22:aa:bb:cc".into())
        );
        assert_eq!(mac_value(&Value::Integer(1)), None);
    }
}

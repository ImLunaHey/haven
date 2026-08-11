use crate::integrations::wake_on_lan::parse_mac;
use anyhow::{Context, Result};
use async_snmp::Oid;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct SnmpTrackerConfig {
    pub id: String,
    pub name: String,
    pub base_oid: String,
    pub mac: String,
}

pub(super) fn validate_trackers(trackers: &[SnmpTrackerConfig], path: &Path) -> Result<()> {
    anyhow::ensure!(
        trackers.len() <= 128,
        "{}: an SNMP device supports at most 128 presence trackers",
        path.display()
    );
    let mut ids = HashSet::new();
    for tracker in trackers {
        let safe_id = !tracker.id.is_empty()
            && tracker.id.len() <= 80
            && tracker.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            });
        let oid = Oid::parse(&tracker.base_oid).context("invalid SNMP tracker base OID")?;
        oid.validate().context("invalid SNMP tracker OID arcs")?;
        anyhow::ensure!(
            safe_id
                && ids.insert(tracker.id.to_ascii_lowercase())
                && !tracker.name.trim().is_empty()
                && tracker.name.len() <= 100
                && oid.len() >= 2
                && parse_mac(&tracker.mac).is_some(),
            "{}: SNMP trackers require a unique safe id, name, base OID and MAC address",
            path.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_normalises_presence_targets() {
        let trackers = vec![SnmpTrackerConfig {
            id: "luna-phone".into(),
            name: "Luna's phone".into(),
            base_oid: "1.3.6.1.2.1.4.22.1.2".into(),
            mac: "00-11-22-AA-BB-CC".into(),
        }];
        assert!(validate_trackers(&trackers, Path::new("test.toml")).is_ok());
        assert_eq!(
            parse_mac(&trackers[0].mac),
            Some([0, 17, 34, 170, 187, 204])
        );
    }

    #[test]
    fn rejects_duplicate_ids_invalid_oids_and_invalid_macs() {
        let tracker = SnmpTrackerConfig {
            id: "phone".into(),
            name: "Phone".into(),
            base_oid: "invalid".into(),
            mac: "not-a-mac".into(),
        };
        assert!(validate_trackers(&[tracker], Path::new("test.toml")).is_err());
    }
}

use super::Presence;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

pub(crate) struct PresenceLeases {
    entries: HashMap<String, Lease>,
}

struct Lease {
    presence: Presence,
    expires_at: Instant,
}

impl PresenceLeases {
    pub(crate) fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    pub(crate) fn upsert(&mut self, presence: Presence, now: Instant) -> Option<Presence> {
        let expires_at = now + std::time::Duration::from_secs(presence.lease_seconds);
        self.entries
            .insert(
                presence.service_id.clone(),
                Lease {
                    presence: presence.clone(),
                    expires_at,
                },
            )
            .and_then(|previous| {
                (previous.presence.device_id != presence.device_id).then_some(previous.presence)
            })
    }

    pub(crate) fn remove(&mut self, service_id: &str) -> Option<Presence> {
        let removed = self.entries.remove(service_id)?.presence;
        (!self
            .entries
            .values()
            .any(|lease| lease.presence.device_id == removed.device_id))
        .then_some(removed)
    }

    pub(crate) fn expire(&mut self, now: Instant) -> Vec<Presence> {
        let expired = self
            .entries
            .iter()
            .filter_map(|(id, lease)| (lease.expires_at <= now).then_some(id.clone()))
            .collect::<Vec<_>>();
        expired
            .into_iter()
            .filter_map(|id| self.remove(&id))
            .collect()
    }

    pub(crate) fn drain(&mut self) -> Vec<Presence> {
        let mut devices = HashSet::new();
        self.entries
            .drain()
            .filter_map(|(_, lease)| {
                devices
                    .insert(lease.presence.device_id.clone())
                    .then_some(lease.presence)
            })
            .collect()
    }

    pub(crate) fn device_count(&self) -> usize {
        self.entries
            .values()
            .map(|lease| lease.presence.device_id.as_str())
            .collect::<HashSet<_>>()
            .len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::IpAddr, time::Duration};

    fn presence(service: &str, device: &str, lease_seconds: u64) -> Presence {
        Presence {
            service_id: service.into(),
            device_id: device.into(),
            firmware_version: "2.0.17559.0".into(),
            source_ip: "10.0.0.42".parse::<IpAddr>().expect("IP"),
            lease_seconds,
        }
    }

    #[test]
    fn renews_leases_and_expires_only_after_the_latest_announcement() {
        let start = Instant::now();
        let mut leases = PresenceLeases::new();
        leases.upsert(presence("service", "console", 4), start);
        leases.upsert(
            presence("service", "console", 4),
            start + Duration::from_secs(3),
        );
        assert!(leases.expire(start + Duration::from_secs(4)).is_empty());
        assert_eq!(leases.expire(start + Duration::from_secs(7)).len(), 1);
        assert_eq!(leases.device_count(), 0);
    }

    #[test]
    fn returns_replaced_device_identity_for_immediate_cleanup() {
        let now = Instant::now();
        let mut leases = PresenceLeases::new();
        leases.upsert(presence("service", "old", 4), now);
        assert_eq!(
            leases
                .upsert(presence("service", "new", 4), now)
                .map(|presence| presence.device_id),
            Some("old".into())
        );
    }
}

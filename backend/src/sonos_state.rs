use crate::integrations::{sonos, upnp::UpnpDevice};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

#[derive(Debug, Clone, Default)]
struct Inner {
    status: String,
    devices: HashMap<String, UpnpDevice>,
    topology: Option<sonos::SonosTopology>,
    alarms: Vec<sonos::SonosAlarm>,
    favorites: Vec<sonos::SonosFavorite>,
}

#[derive(Clone, Default)]
pub(crate) struct SonosState {
    inner: Arc<RwLock<Inner>>,
    subscription_count: Arc<AtomicUsize>,
}

impl SonosState {
    pub(crate) async fn status(&self) -> String {
        let status = self.inner.read().await.status.clone();
        if status.is_empty() {
            "disabled".into()
        } else {
            status
        }
    }

    pub(crate) async fn set_status(&self, status: &str) {
        self.inner.write().await.status = status.into();
    }

    pub(crate) async fn replace(
        &self,
        devices: HashMap<String, UpnpDevice>,
        topology: sonos::SonosTopology,
        alarms: Vec<sonos::SonosAlarm>,
        favorites: Vec<sonos::SonosFavorite>,
    ) -> bool {
        let mut inner = self.inner.write().await;
        let changed = inner.devices != devices
            || inner.topology.as_ref() != Some(&topology)
            || inner.alarms != alarms
            || inner.favorites != favorites;
        inner.devices = devices;
        inner.topology = Some(topology);
        inner.alarms = alarms;
        inner.favorites = favorites;
        changed
    }

    pub(crate) async fn devices(&self) -> Vec<UpnpDevice> {
        self.inner.read().await.devices.values().cloned().collect()
    }

    pub(crate) async fn device(&self, address: &str) -> Option<UpnpDevice> {
        self.inner.read().await.devices.get(address).cloned()
    }

    pub(crate) async fn topology(&self) -> Option<sonos::SonosTopology> {
        self.inner.read().await.topology.clone()
    }

    pub(crate) async fn alarms(&self) -> Vec<sonos::SonosAlarm> {
        self.inner.read().await.alarms.clone()
    }

    pub(crate) async fn favorites(&self) -> Vec<sonos::SonosFavorite> {
        self.inner.read().await.favorites.clone()
    }

    pub(crate) async fn clear(&self) {
        let mut inner = self.inner.write().await;
        inner.devices.clear();
        inner.topology = None;
        inner.alarms.clear();
        inner.favorites.clear();
    }

    pub(crate) fn set_subscription_count(&self, count: usize) {
        self.subscription_count.store(count, Ordering::Relaxed);
    }

    pub(crate) fn subscription_count(&self) -> usize {
        self.subscription_count.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn clearing_runtime_inventory_preserves_explicit_status() {
        let state = SonosState::default();
        state.set_status("connected").await;
        state.clear().await;
        assert_eq!(state.status().await, "connected");
        assert!(state.devices().await.is_empty());
        assert!(state.topology().await.is_none());
        assert!(state.alarms().await.is_empty());
        assert!(state.favorites().await.is_empty());
        assert_eq!(state.subscription_count(), 0);
    }

    #[tokio::test]
    async fn replacement_only_reports_material_inventory_changes() {
        let state = SonosState::default();
        let topology = sonos::SonosTopology { groups: Vec::new() };

        assert!(
            state
                .replace(HashMap::new(), topology.clone(), Vec::new(), Vec::new())
                .await
        );
        assert!(
            !state
                .replace(HashMap::new(), topology, Vec::new(), Vec::new())
                .await
        );
    }
}

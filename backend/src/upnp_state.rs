use crate::integrations::upnp::{DlnaConnection, EventNotification, UpnpDevice};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use thiserror::Error;
use tokio::sync::{Mutex, RwLock, broadcast};

#[derive(Clone)]
pub(crate) struct UpnpState {
    status: Arc<RwLock<String>>,
    devices: Arc<RwLock<HashMap<String, UpnpDevice>>>,
    connections: Arc<Mutex<HashMap<String, DlnaConnection>>>,
    callbacks: Arc<Mutex<HashMap<String, CallbackTarget>>>,
    event_tx: broadcast::Sender<String>,
    subscription_count: Arc<AtomicUsize>,
    xbox_presence_count: Arc<AtomicUsize>,
}

#[derive(Debug, Clone)]
struct CallbackTarget {
    address: String,
    sid: Option<String>,
    last_sequence: Option<u32>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum EventAcceptanceError {
    #[error("unknown UPnP callback token")]
    UnknownToken,
    #[error("UPnP subscription id does not match the callback token")]
    SubscriptionMismatch,
}

impl Default for UpnpState {
    fn default() -> Self {
        let (event_tx, _) = broadcast::channel(64);
        Self {
            status: Arc::new(RwLock::new("disabled".into())),
            devices: Arc::new(RwLock::new(HashMap::new())),
            connections: Arc::new(Mutex::new(HashMap::new())),
            callbacks: Arc::new(Mutex::new(HashMap::new())),
            event_tx,
            subscription_count: Arc::new(AtomicUsize::new(0)),
            xbox_presence_count: Arc::new(AtomicUsize::new(0)),
        }
    }
}

impl UpnpState {
    pub(crate) async fn status(&self) -> String {
        let status = self.status.read().await.clone();
        match (status.as_str(), self.xbox_presence_count()) {
            ("empty" | "disabled", count) if count > 0 => "connected".into(),
            ("error", count) if count > 0 => "degraded".into(),
            _ => status,
        }
    }

    pub(crate) async fn set_status(&self, status: &str) {
        *self.status.write().await = status.into();
    }

    pub(crate) async fn devices(&self) -> Vec<UpnpDevice> {
        self.devices.read().await.values().cloned().collect()
    }

    pub(crate) async fn device(&self, address: &str) -> Option<UpnpDevice> {
        self.devices.read().await.get(address).cloned()
    }

    pub(crate) async fn replace_devices(&self, devices: HashMap<String, UpnpDevice>) {
        self.connections
            .lock()
            .await
            .retain(|address, _| devices.contains_key(address));
        *self.devices.write().await = devices;
    }

    pub(crate) async fn clear_devices(&self) {
        self.devices.write().await.clear();
        self.connections.lock().await.clear();
    }

    pub(crate) async fn connection(&self, address: &str) -> Option<DlnaConnection> {
        self.connections.lock().await.get(address).copied()
    }

    pub(crate) async fn take_connection(&self, address: &str) -> Option<DlnaConnection> {
        self.connections.lock().await.remove(address)
    }

    pub(crate) async fn set_connection(&self, address: String, connection: DlnaConnection) {
        self.connections.lock().await.insert(address, connection);
    }

    pub(crate) async fn register_callback(&self, token: String, address: String) {
        self.callbacks.lock().await.insert(
            token,
            CallbackTarget {
                address,
                sid: None,
                last_sequence: None,
            },
        );
    }

    pub(crate) async fn activate_callback(&self, token: &str, sid: &str) -> bool {
        let mut callbacks = self.callbacks.lock().await;
        let Some(target) = callbacks.get_mut(token) else {
            return false;
        };
        if target.sid.as_deref().is_some_and(|current| current != sid) {
            return false;
        }
        target.sid = Some(sid.to_owned());
        true
    }

    pub(crate) async fn remove_callback(&self, token: &str) {
        self.callbacks.lock().await.remove(token);
    }

    pub(crate) async fn accept_event(
        &self,
        token: &str,
        event: &EventNotification,
    ) -> Result<Option<String>, EventAcceptanceError> {
        let mut callbacks = self.callbacks.lock().await;
        let target = callbacks
            .get_mut(token)
            .ok_or(EventAcceptanceError::UnknownToken)?;
        if target.sid.as_deref().is_some_and(|sid| sid != event.sid) {
            return Err(EventAcceptanceError::SubscriptionMismatch);
        }
        target.sid.get_or_insert_with(|| event.sid.clone());
        if target.last_sequence == Some(event.sequence) {
            return Ok(None);
        }
        target.last_sequence = Some(event.sequence);
        Ok(Some(target.address.clone()))
    }

    pub(crate) fn publish_event(&self, address: String) {
        let _ = self.event_tx.send(address);
    }

    pub(crate) fn subscribe_events(&self) -> broadcast::Receiver<String> {
        self.event_tx.subscribe()
    }

    pub(crate) fn set_subscription_count(&self, count: usize) {
        self.subscription_count.store(count, Ordering::Relaxed);
    }

    pub(crate) fn subscription_count(&self) -> usize {
        self.subscription_count.load(Ordering::Relaxed)
    }

    pub(crate) fn set_xbox_presence_count(&self, count: usize) {
        self.xbox_presence_count.store(count, Ordering::Relaxed);
    }

    pub(crate) fn xbox_presence_count(&self) -> usize {
        self.xbox_presence_count.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn callbacks_bind_random_tokens_to_one_sid_and_deduplicate_sequences() {
        let state = UpnpState::default();
        state
            .register_callback("secret".into(), "upnp:renderer".into())
            .await;
        let event = EventNotification {
            sid: "uuid:lease-1".into(),
            sequence: 0,
        };
        assert_eq!(
            state.accept_event("secret", &event).await,
            Ok(Some("upnp:renderer".into()))
        );
        assert_eq!(state.accept_event("secret", &event).await, Ok(None));
        assert_eq!(
            state
                .accept_event(
                    "secret",
                    &EventNotification {
                        sid: "uuid:spoofed".into(),
                        sequence: 1,
                    },
                )
                .await,
            Err(EventAcceptanceError::SubscriptionMismatch)
        );
        assert_eq!(
            state.accept_event("missing", &event).await,
            Err(EventAcceptanceError::UnknownToken)
        );
    }

    #[tokio::test]
    async fn renderer_connections_have_one_owner_and_are_consumed_atomically() {
        let state = UpnpState::default();
        let connection = DlnaConnection {
            connection_id: 4,
            av_transport_id: 5,
            rendering_control_id: 6,
        };
        state
            .set_connection("upnp:renderer".into(), connection)
            .await;
        assert_eq!(state.connection("upnp:renderer").await, Some(connection));
        assert_eq!(
            state.take_connection("upnp:renderer").await,
            Some(connection)
        );
        assert_eq!(state.take_connection("upnp:renderer").await, None);
    }

    #[tokio::test]
    async fn xbox_presence_makes_an_otherwise_empty_lan_controller_connected() {
        let state = UpnpState::default();
        state.set_status("empty").await;
        state.set_xbox_presence_count(1);
        assert_eq!(state.status().await, "connected");
        state.set_xbox_presence_count(0);
        assert_eq!(state.status().await, "empty");
    }
}

mod callback;
mod desired;

use crate::{config::UpnpConfig, integrations::upnp, upnp_state::UpnpState};
use anyhow::{Context, Result};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use uuid::Uuid;

use callback::callback_url;
use desired::{DesiredSubscription, desired_subscriptions};

const LEASE_SECONDS: u64 = 300;

#[derive(Default)]
pub(crate) struct SubscriptionManager {
    active: HashMap<String, ActiveSubscription>,
    retry_after: HashMap<String, Instant>,
    client: Option<(u64, reqwest::Client)>,
}

struct ActiveSubscription {
    address: String,
    event_url: reqwest::Url,
    token: String,
    sid: String,
    renew_at: Instant,
    renewal_failures: u8,
}

impl SubscriptionManager {
    pub(crate) async fn maintain(
        &mut self,
        state: &UpnpState,
        config: &UpnpConfig,
        server_bind: &str,
        devices: &[upnp::UpnpDevice],
        address_of: fn(&upnp::UpnpDevice) -> Option<String>,
    ) {
        let client = match self.client(config) {
            Ok(client) => client,
            Err(error) => {
                tracing::warn!(%error, "could not create UPnP event client");
                return;
            }
        };
        let desired = desired_subscriptions(devices, address_of);
        self.remove_stale(state, &client, &desired).await;
        self.renew_due(state, &client).await;
        for subscription in desired.values() {
            if self.active.contains_key(&subscription.key) {
                continue;
            }
            if self
                .retry_after
                .get(&subscription.key)
                .is_some_and(|retry| Instant::now() < *retry)
            {
                continue;
            }
            if let Err(error) = self.create(state, &client, server_bind, subscription).await {
                self.retry_after.insert(
                    subscription.key.clone(),
                    Instant::now() + Duration::from_secs(60),
                );
                tracing::debug!(
                    %error,
                    address = %subscription.address,
                    service = %subscription.event_url,
                    "UPnP service does not accept event subscriptions"
                );
            } else {
                self.retry_after.remove(&subscription.key);
            }
        }
    }

    pub(crate) async fn clear(&mut self, state: &UpnpState) {
        let active = self
            .active
            .drain()
            .map(|(_, value)| value)
            .collect::<Vec<_>>();
        if let Some((_, client)) = &self.client {
            for subscription in &active {
                let _ =
                    upnp::unsubscribe_events(client, &subscription.event_url, &subscription.sid)
                        .await;
            }
        }
        for subscription in &active {
            state.remove_callback(&subscription.token).await;
        }
        self.retry_after.clear();
    }

    pub(crate) fn active_count(&self) -> usize {
        self.active.len()
    }

    fn client(&mut self, config: &UpnpConfig) -> Result<reqwest::Client> {
        if self
            .client
            .as_ref()
            .is_none_or(|(timeout, _)| *timeout != config.timeout_seconds)
        {
            self.client = Some((config.timeout_seconds, upnp::client(config)?));
        }
        self.client
            .as_ref()
            .map(|(_, client)| client.clone())
            .context("UPnP event client is unavailable")
    }

    async fn create(
        &mut self,
        state: &UpnpState,
        client: &reqwest::Client,
        server_bind: &str,
        desired: &DesiredSubscription,
    ) -> Result<()> {
        let token = Uuid::new_v4().simple().to_string();
        let callback = callback_url(&desired.event_url, server_bind, &token).await?;
        state
            .register_callback(token.clone(), desired.address.clone())
            .await;
        let lease = match upnp::subscribe_events(
            client,
            &desired.event_url,
            &callback,
            LEASE_SECONDS,
        )
        .await
        {
            Ok(lease) => lease,
            Err(error) => {
                state.remove_callback(&token).await;
                return Err(error);
            }
        };
        if !state.activate_callback(&token, &lease.sid).await {
            state.remove_callback(&token).await;
            let _ = upnp::unsubscribe_events(client, &desired.event_url, &lease.sid).await;
            anyhow::bail!("UPnP device changed its SID during initial delivery");
        }
        self.active.insert(
            desired.key.clone(),
            ActiveSubscription {
                address: desired.address.clone(),
                event_url: desired.event_url.clone(),
                token,
                sid: lease.sid,
                renew_at: Instant::now() + lease.renew_after,
                renewal_failures: 0,
            },
        );
        Ok(())
    }

    async fn renew_due(&mut self, state: &UpnpState, client: &reqwest::Client) {
        let due = self
            .active
            .iter()
            .filter(|(_, subscription)| Instant::now() >= subscription.renew_at)
            .map(|(key, _)| key.clone())
            .collect::<Vec<_>>();
        let mut exhausted = Vec::new();
        for key in due {
            let Some(subscription) = self.active.get_mut(&key) else {
                continue;
            };
            match upnp::renew_events(
                client,
                &subscription.event_url,
                &subscription.sid,
                LEASE_SECONDS,
            )
            .await
            {
                Ok(lease) if lease.sid == subscription.sid => {
                    subscription.renew_at = Instant::now() + lease.renew_after;
                    subscription.renewal_failures = 0;
                }
                Ok(_) => {
                    tracing::debug!(address = %subscription.address, "UPnP renewal changed SID");
                    exhausted.push(key);
                }
                Err(error) => {
                    subscription.renewal_failures = subscription.renewal_failures.saturating_add(1);
                    subscription.renew_at = Instant::now() + Duration::from_secs(15);
                    tracing::debug!(%error, address = %subscription.address, "UPnP event renewal failed");
                    if subscription.renewal_failures >= 3 {
                        exhausted.push(key);
                    }
                }
            }
        }
        for key in exhausted {
            if let Some(subscription) = self.active.remove(&key) {
                state.remove_callback(&subscription.token).await;
            }
        }
    }

    async fn remove_stale(
        &mut self,
        state: &UpnpState,
        client: &reqwest::Client,
        desired: &HashMap<String, DesiredSubscription>,
    ) {
        let stale = self
            .active
            .keys()
            .filter(|key| !desired.contains_key(*key))
            .cloned()
            .collect::<Vec<_>>();
        self.retry_after.retain(|key, _| desired.contains_key(key));
        for key in stale {
            if let Some(subscription) = self.active.remove(&key) {
                let _ =
                    upnp::unsubscribe_events(client, &subscription.event_url, &subscription.sid)
                        .await;
                state.remove_callback(&subscription.token).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn clearing_one_manager_preserves_other_protocol_callbacks() {
        let state = UpnpState::default();
        state
            .register_callback("sonos-token".into(), "sonos:RINCON_A".into())
            .await;
        state
            .register_callback("gateway-token".into(), "upnp:router".into())
            .await;
        assert!(state.activate_callback("sonos-token", "uuid:sonos").await);
        assert!(
            state
                .activate_callback("gateway-token", "uuid:gateway")
                .await
        );
        let mut manager = SubscriptionManager::default();
        manager.active.insert(
            "sonos".into(),
            ActiveSubscription {
                address: "sonos:RINCON_A".into(),
                event_url: reqwest::Url::parse("http://10.0.0.3/events").expect("event URL"),
                token: "sonos-token".into(),
                sid: "uuid:sonos".into(),
                renew_at: Instant::now() + Duration::from_secs(60),
                renewal_failures: 0,
            },
        );

        manager.clear(&state).await;

        let event = upnp::EventNotification {
            sid: "uuid:gateway".into(),
            sequence: 1,
        };
        assert_eq!(
            state.accept_event("gateway-token", &event).await,
            Ok(Some("upnp:router".into()))
        );
        assert_eq!(manager.active_count(), 0);
    }

    #[tokio::test]
    async fn manager_delivers_callbacks_using_the_owning_protocol_identity() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let endpoint = listener.local_addr().expect("endpoint");
        let exchange = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut request = Vec::new();
            let mut buffer = [0_u8; 2048];
            while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                let size = stream.read(&mut buffer).await.expect("read");
                if size == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..size]);
            }
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nSID: uuid:sonos-lease\r\nTIMEOUT: Second-120\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .await
                .expect("response");
        });
        let device = upnp::UpnpDevice {
            udn: "uuid:RINCON_A".into(),
            name: "Lounge".into(),
            manufacturer: Some("Sonos".into()),
            model: None,
            location: reqwest::Url::parse(&format!("http://{endpoint}/device.xml"))
                .expect("location"),
            device_type: "ZonePlayer".into(),
            services: vec![upnp::Service {
                service_type: "AVTransport".into(),
                scpd_url: None,
                control_url: reqwest::Url::parse(&format!("http://{endpoint}/control"))
                    .expect("control"),
                event_sub_url: Some(
                    reqwest::Url::parse(&format!("http://{endpoint}/events")).expect("events"),
                ),
            }],
        };
        let config = UpnpConfig {
            enabled: true,
            scan_seconds: 300,
            search_seconds: 3,
            timeout_seconds: 5,
        };
        let state = UpnpState::default();
        let mut manager = SubscriptionManager::default();

        manager
            .maintain(&state, &config, "127.0.0.1:8080", &[device], |_| {
                Some("sonos:RINCON_A".into())
            })
            .await;
        exchange.await.expect("exchange");

        let subscription = manager.active.values().next().expect("subscription");
        let event = upnp::EventNotification {
            sid: subscription.sid.clone(),
            sequence: 0,
        };
        assert_eq!(
            state.accept_event(&subscription.token, &event).await,
            Ok(Some("sonos:RINCON_A".into()))
        );
        assert_eq!(manager.active_count(), 1);
    }
}

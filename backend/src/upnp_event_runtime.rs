use crate::{config::UpnpConfig, integrations::upnp, upnp_state::UpnpState};
use anyhow::{Context, Result};
use std::{
    collections::{HashMap, HashSet},
    net::{IpAddr, SocketAddr},
    time::{Duration, Instant},
};
use tokio::net::UdpSocket;
use uuid::Uuid;

const LEASE_SECONDS: u64 = 300;
const MAX_SUBSCRIPTIONS: usize = 256;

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

#[derive(Clone)]
struct DesiredSubscription {
    key: String,
    address: String,
    event_url: reqwest::Url,
}

impl SubscriptionManager {
    pub(crate) async fn maintain(
        &mut self,
        state: &UpnpState,
        config: &UpnpConfig,
        server_bind: &str,
        devices: &[upnp::UpnpDevice],
    ) {
        let client = match self.client(config) {
            Ok(client) => client,
            Err(error) => {
                tracing::warn!(%error, "could not create UPnP event client");
                return;
            }
        };
        let desired = desired_subscriptions(devices);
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
        state.set_subscription_count(self.active.len());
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
        state.clear_callbacks().await;
        state.set_subscription_count(0);
        self.retry_after.clear();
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

fn desired_subscriptions(devices: &[upnp::UpnpDevice]) -> HashMap<String, DesiredSubscription> {
    let mut seen = HashSet::new();
    let mut subscriptions = HashMap::new();
    for device in devices {
        let address = upnp::address(&device.udn);
        for service in &device.services {
            let Some(event_url) = service.event_sub_url.clone() else {
                continue;
            };
            let key = format!("{address}|{event_url}");
            if seen.insert(key.clone()) {
                subscriptions.insert(
                    key.clone(),
                    DesiredSubscription {
                        key,
                        address: address.clone(),
                        event_url,
                    },
                );
            }
            if subscriptions.len() >= MAX_SUBSCRIPTIONS {
                return subscriptions;
            }
        }
    }
    subscriptions
}

async fn callback_url(
    event_url: &reqwest::Url,
    server_bind: &str,
    token: &str,
) -> Result<reqwest::Url> {
    let host = event_url
        .host_str()
        .and_then(|host| host.parse::<IpAddr>().ok())
        .context("UPnP event host is not an IP address")?;
    let endpoint = SocketAddr::new(
        host,
        event_url
            .port_or_known_default()
            .context("UPnP event URL has no port")?,
    );
    let bind = if endpoint.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = UdpSocket::bind(bind)
        .await
        .context("could not select UPnP callback route")?;
    socket
        .connect(endpoint)
        .await
        .context("could not select UPnP callback address")?;
    let local_ip = socket.local_addr()?.ip();
    let callback_port = server_bind
        .parse::<SocketAddr>()
        .context("server bind must be a socket address for UPnP eventing")?
        .port();
    let host = match local_ip {
        IpAddr::V4(address) => address.to_string(),
        IpAddr::V6(address) => format!("[{address}]"),
    };
    reqwest::Url::parse(&format!(
        "http://{host}:{callback_port}/api/integrations/upnp/events/{token}"
    ))
    .context("could not build UPnP callback URL")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn callback_uses_the_route_to_the_device_and_public_server_port() {
        let url = callback_url(
            &reqwest::Url::parse("http://127.0.0.1:1400/events").expect("event URL"),
            "0.0.0.0:8080",
            "secret",
        )
        .await
        .expect("callback URL");
        assert_eq!(
            url.as_str(),
            "http://127.0.0.1:8080/api/integrations/upnp/events/secret"
        );
    }

    #[test]
    fn desired_services_are_bounded_and_deduplicated() {
        let event_url = reqwest::Url::parse("http://10.0.0.2/events").expect("event URL");
        let device = upnp::UpnpDevice {
            udn: "uuid:renderer".into(),
            name: "Renderer".into(),
            manufacturer: None,
            model: None,
            location: reqwest::Url::parse("http://10.0.0.2/device.xml").expect("location"),
            device_type: "MediaRenderer".into(),
            services: vec![
                upnp::Service {
                    service_type: "AVTransport".into(),
                    control_url: reqwest::Url::parse("http://10.0.0.2/control").expect("control"),
                    event_sub_url: Some(event_url.clone()),
                },
                upnp::Service {
                    service_type: "RenderingControl".into(),
                    control_url: reqwest::Url::parse("http://10.0.0.2/render").expect("control"),
                    event_sub_url: Some(event_url),
                },
            ],
        };
        let desired = desired_subscriptions(&[device]);
        assert_eq!(desired.len(), 1);
        assert_eq!(
            desired.values().next().map(|item| item.address.as_str()),
            Some("upnp:renderer")
        );
    }
}

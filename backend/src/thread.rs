use crate::{config::ThreadConfig, domain::RealtimeEvent};
use arc_swap::ArcSwap;
use chrono::Utc;
use std::{sync::Arc, time::Duration};
use tokio::sync::{RwLock, broadcast};

mod discovery;
mod models;

pub(crate) use models::{ThreadBorderRouter, ThreadControllerState, ThreadNetworkStatus};

#[derive(Clone)]
pub(crate) struct ThreadService {
    status: Arc<RwLock<ThreadNetworkStatus>>,
    realtime: broadcast::Sender<RealtimeEvent>,
}

impl ThreadService {
    pub(crate) fn new(config: &ThreadConfig, realtime: broadcast::Sender<RealtimeEvent>) -> Self {
        let mut status = ThreadNetworkStatus::disabled();
        if config.enabled {
            status.enabled = true;
            status.state = ThreadControllerState::Discovering;
            status.detail = "Looking for Thread border routers on the local network.".into();
        }
        Self {
            status: Arc::new(RwLock::new(status)),
            realtime,
        }
    }

    pub(crate) async fn status(&self) -> ThreadNetworkStatus {
        self.status.read().await.clone()
    }

    async fn disable(&self) {
        let next = ThreadNetworkStatus::disabled();
        if *self.status.read().await != next {
            *self.status.write().await = next;
            let _ = self.realtime.send(RealtimeEvent::ThreadChanged);
        }
    }

    async fn refresh(&self, search_seconds: u64) {
        {
            let mut status = self.status.write().await;
            status.enabled = true;
            status.state = ThreadControllerState::Discovering;
            status.detail = "Looking for Thread border routers on the local network.".into();
        }
        let next = match discovery::discover(search_seconds).await {
            Ok(routers) => {
                let count = routers.len();
                ThreadNetworkStatus {
                    enabled: true,
                    state: if routers.is_empty() {
                        ThreadControllerState::Empty
                    } else {
                        ThreadControllerState::Connected
                    },
                    detail: if routers.is_empty() {
                        "No Thread border routers answered on this network segment.".into()
                    } else {
                        format!(
                            "{count} Thread border router{} available locally.",
                            if count == 1 { " is" } else { "s are" }
                        )
                    },
                    routers,
                    last_scan_at: Some(Utc::now()),
                }
            }
            Err(error) => ThreadNetworkStatus {
                enabled: true,
                state: ThreadControllerState::Error,
                detail: format!("Thread discovery failed: {error}"),
                routers: self.status.read().await.routers.clone(),
                last_scan_at: Some(Utc::now()),
            },
        };
        *self.status.write().await = next;
        let _ = self.realtime.send(RealtimeEvent::ThreadChanged);
    }
}

pub(crate) async fn supervise(service: ThreadService, config: Arc<ArcSwap<crate::config::Config>>) {
    loop {
        let next = config.load().thread.clone();
        if !next.enabled {
            service.disable().await;
        } else {
            service.refresh(next.search_seconds).await;
        }
        wait_until_change(&config, &next, next.scan_seconds).await;
    }
}

async fn wait_until_change(
    config: &Arc<ArcSwap<crate::config::Config>>,
    current: &ThreadConfig,
    seconds: u64,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(seconds);
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &config.load().thread != current || tokio::time::Instant::now() >= deadline {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn disabled_service_has_an_explicit_non_error_state() {
        let (realtime, _) = broadcast::channel(4);
        let service = ThreadService::new(
            &ThreadConfig {
                enabled: false,
                ..ThreadConfig::default()
            },
            realtime,
        );

        assert_eq!(
            service.status().await.state,
            ThreadControllerState::Disabled
        );
    }
}

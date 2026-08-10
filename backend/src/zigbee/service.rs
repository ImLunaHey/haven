use std::{collections::HashMap, path::PathBuf, sync::Arc};

use apis_saltans_coordinator::Network as CoordinatorNetworkEvent;
use chrono::Utc;
use tokio::sync::{RwLock, broadcast, mpsc};

use super::{Command, ZigbeeService};
use crate::{
    config::ZigbeeConfig,
    domain::{RealtimeEvent, ZigbeeCommissioningStatus, ZigbeeControllerState, ZigbeeDiagnostics},
};

impl ZigbeeService {
    pub fn new(config: &ZigbeeConfig, realtime: broadcast::Sender<RealtimeEvent>) -> Self {
        Self {
            status: Arc::new(RwLock::new(status_for_config(config))),
            commands: Arc::new(RwLock::new(None)),
            targets: Arc::new(RwLock::new(HashMap::new())),
            network_startup: Arc::new(tokio::sync::Mutex::new(None)),
            backup_path: Arc::new(RwLock::new(PathBuf::from(&config.network_backup))),
            ota_storage: Arc::new(RwLock::new(PathBuf::from(&config.ota_storage))),
            ota_statuses: Arc::new(RwLock::new(HashMap::new())),
            ota_cancellations: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            diagnostics: Arc::new(RwLock::new(ZigbeeDiagnostics {
                controller_state: status_for_config(config).state,
                connected_since: None,
                reconnect_attempts: 0,
                reports_received: 0,
                last_report_at: None,
                commands_succeeded: 0,
                commands_failed: 0,
                last_error: None,
            })),
            realtime,
        }
    }

    pub async fn status(&self) -> ZigbeeCommissioningStatus {
        self.status.read().await.clone()
    }

    pub async fn integration_status(&self) -> String {
        match self.status.read().await.state {
            ZigbeeControllerState::Disabled => "disabled",
            ZigbeeControllerState::Connecting => "connecting",
            ZigbeeControllerState::Ready | ZigbeeControllerState::Commissioning => "connected",
            ZigbeeControllerState::Error => "error",
        }
        .into()
    }

    pub async fn diagnostics(&self) -> ZigbeeDiagnostics {
        let mut diagnostics = self.diagnostics.read().await.clone();
        diagnostics.controller_state = self.status.read().await.state.clone();
        diagnostics
    }

    pub(super) async fn set_commands(&self, commands: Option<mpsc::Sender<Command>>) {
        *self.commands.write().await = commands;
    }

    pub(super) async fn update(&self, update: impl FnOnce(&mut ZigbeeCommissioningStatus)) {
        let mut status = self.status.write().await;
        update(&mut status);
        drop(status);
        let _ = self.realtime.send(RealtimeEvent::ZigbeeChanged);
    }

    pub(super) async fn configure(&self, config: &ZigbeeConfig) {
        for (_, cancellation) in self.ota_cancellations.lock().await.drain() {
            let _ = cancellation.send(());
        }
        self.targets.write().await.clear();
        *self.backup_path.write().await = PathBuf::from(&config.network_backup);
        *self.ota_storage.write().await = PathBuf::from(&config.ota_storage);
        if config.enabled {
            let mut diagnostics = self.diagnostics.write().await;
            diagnostics.reconnect_attempts = diagnostics.reconnect_attempts.saturating_add(1);
        }
        self.update(|status| {
            status.enabled = config.enabled;
            status.transport = config.transport.clone();
            status.channel = config.channel;
            status.session_id = None;
            status.permit_join_until = None;
            if !config.enabled {
                status.state = ZigbeeControllerState::Disabled;
                status.detail = "Native Zigbee is disabled in haven.toml.".into();
            } else {
                status.state = ZigbeeControllerState::Connecting;
                status.detail = "Connecting directly to the Zigbee coordinator…".into();
            }
        })
        .await;
    }

    pub(super) async fn mark_ready(&self) {
        {
            let mut diagnostics = self.diagnostics.write().await;
            diagnostics.connected_since.get_or_insert_with(Utc::now);
            diagnostics.last_error = None;
        }
        self.update(|status| {
            status.state = ZigbeeControllerState::Ready;
            status.session_id = None;
            status.permit_join_until = None;
            status.detail = "Coordinator connected. Pairing is closed.".into();
        })
        .await;
    }

    pub(super) async fn mark_error(&self, error: impl std::fmt::Display) {
        let error = error.to_string();
        {
            let mut diagnostics = self.diagnostics.write().await;
            diagnostics.connected_since = None;
            diagnostics.last_error = Some(error.clone());
        }
        self.set_commands(None).await;
        self.update(|status| {
            status.state = ZigbeeControllerState::Error;
            status.session_id = None;
            status.permit_join_until = None;
            status.detail = format!("Coordinator unavailable: {error}");
        })
        .await;
    }

    pub(super) async fn record_command(&self, result: &Result<(), String>) {
        let mut diagnostics = self.diagnostics.write().await;
        if result.is_ok() {
            diagnostics.commands_succeeded = diagnostics.commands_succeeded.saturating_add(1);
        } else {
            diagnostics.commands_failed = diagnostics.commands_failed.saturating_add(1);
        }
    }

    pub(super) async fn record_report(&self) {
        let mut diagnostics = self.diagnostics.write().await;
        diagnostics.reports_received = diagnostics.reports_received.saturating_add(1);
        diagnostics.last_report_at = Some(Utc::now());
    }

    pub(super) async fn mark_network(&self, event: CoordinatorNetworkEvent) {
        match event {
            CoordinatorNetworkEvent::Opened => {
                self.update(|status| status.state = ZigbeeControllerState::Commissioning)
                    .await;
            }
            CoordinatorNetworkEvent::Closed | CoordinatorNetworkEvent::Up => {
                self.mark_ready().await;
            }
            CoordinatorNetworkEvent::Down => {
                self.update(|status| {
                    status.state = ZigbeeControllerState::Connecting;
                    status.detail = "The Zigbee network is reconnecting…".into();
                })
                .await;
            }
            CoordinatorNetworkEvent::Error(error) => self.mark_error(error).await,
        }
    }
}

fn status_for_config(config: &ZigbeeConfig) -> ZigbeeCommissioningStatus {
    ZigbeeCommissioningStatus {
        enabled: config.enabled,
        state: if config.enabled {
            ZigbeeControllerState::Connecting
        } else {
            ZigbeeControllerState::Disabled
        },
        transport: config.transport.clone(),
        channel: config.channel,
        session_id: None,
        permit_join_until: None,
        discovered_devices: 0,
        detail: if config.enabled {
            "Connecting directly to the Zigbee coordinator…".into()
        } else {
            "Native Zigbee is disabled in haven.toml.".into()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn integration_health_tracks_the_live_controller() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert_eq!(service.integration_status().await, "disabled");
        service.mark_ready().await;
        assert_eq!(service.integration_status().await, "connected");
        service.mark_error("radio disconnected").await;
        assert_eq!(service.integration_status().await, "error");
        assert_eq!(
            service.diagnostics().await.last_error.as_deref(),
            Some("radio disconnected")
        );
    }

    #[tokio::test]
    async fn diagnostics_count_reports_commands_and_reconnects() {
        let (realtime, _) = broadcast::channel(4);
        let config = ZigbeeConfig {
            enabled: true,
            ..ZigbeeConfig::default()
        };
        let service = ZigbeeService::new(&config, realtime);
        service.configure(&config).await;
        service.mark_ready().await;
        service.record_report().await;
        service.record_command(&Ok(())).await;
        service.record_command(&Err("offline".into())).await;

        let diagnostics = service.diagnostics().await;
        assert_eq!(diagnostics.controller_state, ZigbeeControllerState::Ready);
        assert_eq!(diagnostics.reconnect_attempts, 1);
        assert_eq!(diagnostics.reports_received, 1);
        assert_eq!(diagnostics.commands_succeeded, 1);
        assert_eq!(diagnostics.commands_failed, 1);
        assert!(diagnostics.connected_since.is_some());
        assert!(diagnostics.last_report_at.is_some());
    }
}

use tokio::sync::oneshot;
use uuid::Uuid;

use super::{Command, NetworkBackupError, NetworkStartup, ZigbeeService};
use crate::domain::{
    RestoreZigbeeNetworkInput, ZigbeeBackupStatus, ZigbeeCommissioningStatus,
    ZigbeeControllerState, ZigbeeNetworkBackup,
};

use super::network_backup::{
    load_network_backup, network_fingerprint, new_network_backup, persist_network_backup,
    validate_network_backup,
};

const MIN_COMMISSIONING_SECONDS: u64 = 30;
const MAX_COMMISSIONING_SECONDS: u64 = 254;
const FORM_NETWORK_CONFIRMATION: &str = "CREATE NEW ZIGBEE NETWORK";
const RESTORE_NETWORK_CONFIRMATION: &str = "RESTORE ZIGBEE NETWORK";

impl ZigbeeService {
    pub async fn create_network(
        &self,
        confirmation: &str,
    ) -> Result<ZigbeeCommissioningStatus, CreateNetworkError> {
        if confirmation != FORM_NETWORK_CONFIRMATION {
            return Err(CreateNetworkError::ConfirmationRequired);
        }
        let status = self.status.read().await;
        if !status.enabled {
            return Err(CreateNetworkError::Disabled);
        }
        if status.state != ZigbeeControllerState::Error {
            return Err(CreateNetworkError::ControllerNotFailed);
        }
        let channel = status.channel;
        drop(status);
        let backup = new_network_backup(channel);
        let path = self.backup_path.read().await.clone();
        persist_network_backup(path, backup.clone())
            .await
            .map_err(CreateNetworkError::Backup)?;
        *self.network_startup.lock().await = Some(NetworkStartup::Create(backup));
        self.update(|status| {
            status.state = ZigbeeControllerState::Connecting;
            status.detail = "Creating a new encrypted Zigbee network…".into();
        })
        .await;
        Ok(self.status().await)
    }

    pub(super) async fn take_network_startup(&self) -> Option<NetworkStartup> {
        self.network_startup.lock().await.take()
    }

    pub async fn backup_status(&self) -> ZigbeeBackupStatus {
        match self.load_backup().await {
            Ok(backup) => ZigbeeBackupStatus {
                available: true,
                created_at: Some(backup.created_at),
                network_fingerprint: Some(network_fingerprint(&backup)),
            },
            Err(_) => ZigbeeBackupStatus {
                available: false,
                created_at: None,
                network_fingerprint: None,
            },
        }
    }

    pub async fn export_backup(&self) -> Result<ZigbeeNetworkBackup, NetworkBackupError> {
        self.load_backup().await
    }

    pub async fn restore_network(
        &self,
        input: RestoreZigbeeNetworkInput,
    ) -> Result<ZigbeeCommissioningStatus, RestoreNetworkError> {
        if input.confirmation != RESTORE_NETWORK_CONFIRMATION {
            return Err(RestoreNetworkError::ConfirmationRequired);
        }
        let status = self.status.read().await;
        if !status.enabled {
            return Err(RestoreNetworkError::Disabled);
        }
        if matches!(
            status.state,
            ZigbeeControllerState::Connecting | ZigbeeControllerState::Commissioning
        ) {
            return Err(RestoreNetworkError::Busy);
        }
        drop(status);
        validate_network_backup(&input.backup).map_err(RestoreNetworkError::InvalidBackup)?;
        let path = self.backup_path.read().await.clone();
        persist_network_backup(path, input.backup.clone())
            .await
            .map_err(RestoreNetworkError::Storage)?;
        *self.network_startup.lock().await = Some(NetworkStartup::Restore(input.backup));
        self.update(|status| {
            status.state = ZigbeeControllerState::Connecting;
            status.detail = "Restoring the encrypted Zigbee network…".into();
        })
        .await;
        Ok(self.status().await)
    }

    async fn load_backup(&self) -> Result<ZigbeeNetworkBackup, NetworkBackupError> {
        let path = self.backup_path.read().await.clone();
        load_network_backup(path).await
    }

    pub async fn start_commissioning(
        &self,
        duration_seconds: u64,
    ) -> Result<ZigbeeCommissioningStatus, StartCommissioningError> {
        if !(MIN_COMMISSIONING_SECONDS..=MAX_COMMISSIONING_SECONDS).contains(&duration_seconds) {
            return Err(StartCommissioningError::InvalidDuration);
        }
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or(StartCommissioningError::ControllerUnavailable)?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::PermitJoin {
                seconds: duration_seconds as u8,
                response,
            })
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?;
        let expires_at = result
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?
            .map_err(StartCommissioningError::Coordinator)?;
        self.update(|status| {
            status.state = ZigbeeControllerState::Commissioning;
            status.session_id = Some(Uuid::new_v4());
            status.permit_join_until = Some(expires_at);
            status.detail = "Pairing is open. Put one Zigbee device into pairing mode.".into();
        })
        .await;
        Ok(self.status().await)
    }

    pub async fn stop_commissioning(
        &self,
    ) -> Result<ZigbeeCommissioningStatus, StartCommissioningError> {
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or(StartCommissioningError::ControllerUnavailable)?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::PermitJoin {
                seconds: 0,
                response,
            })
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?;
        result
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?
            .map_err(StartCommissioningError::Coordinator)?;
        self.mark_ready().await;
        Ok(self.status().await)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StartCommissioningError {
    #[error("duration must be between 30 and 254 seconds")]
    InvalidDuration,
    #[error("the Zigbee coordinator is not ready")]
    ControllerUnavailable,
    #[error("the Zigbee coordinator rejected pairing: {0}")]
    Coordinator(String),
}

#[derive(Debug, thiserror::Error)]
pub enum CreateNetworkError {
    #[error("type the required confirmation before creating a Zigbee network")]
    ConfirmationRequired,
    #[error("native Zigbee is disabled")]
    Disabled,
    #[error("a new network can only be created after network startup fails")]
    ControllerNotFailed,
    #[error("could not safeguard the new Zigbee network: {0}")]
    Backup(NetworkBackupError),
}

#[derive(Debug, thiserror::Error)]
pub enum RestoreNetworkError {
    #[error("type the required confirmation before restoring a Zigbee network")]
    ConfirmationRequired,
    #[error("native Zigbee is disabled")]
    Disabled,
    #[error("the coordinator is busy")]
    Busy,
    #[error("invalid Zigbee network backup: {0}")]
    InvalidBackup(String),
    #[error("could not store the Zigbee network backup: {0}")]
    Storage(NetworkBackupError),
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use tokio::sync::{broadcast, mpsc};

    use super::*;
    use crate::config::ZigbeeConfig;

    #[tokio::test]
    async fn rejects_commissioning_without_a_ready_controller() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert!(matches!(
            service.start_commissioning(120).await,
            Err(StartCommissioningError::ControllerUnavailable)
        ));
    }

    #[tokio::test]
    async fn network_formation_is_explicit_and_consumed_once() {
        let (realtime, _) = broadcast::channel(4);
        let backup_path =
            std::env::temp_dir().join(format!("haven-zigbee-network-{}.json", Uuid::new_v4()));
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                network_backup: backup_path.to_string_lossy().into_owned(),
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        service.mark_error("no network").await;
        assert!(matches!(
            service.create_network("yes").await,
            Err(CreateNetworkError::ConfirmationRequired)
        ));
        assert!(service.take_network_startup().await.is_none());

        let status = service
            .create_network(FORM_NETWORK_CONFIRMATION)
            .await
            .expect("explicit formation request");
        assert_eq!(status.state, ZigbeeControllerState::Connecting);
        assert!(matches!(
            service.take_network_startup().await,
            Some(NetworkStartup::Create(_))
        ));
        assert!(service.take_network_startup().await.is_none());
        assert!(service.backup_status().await.available);
        std::fs::remove_file(backup_path).expect("remove test backup");
    }

    #[tokio::test]
    async fn restore_requires_confirmation_before_reinitializing_radio() {
        let (realtime, _) = broadcast::channel(4);
        let backup_path =
            std::env::temp_dir().join(format!("haven-zigbee-restore-{}.json", Uuid::new_v4()));
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                network_backup: backup_path.to_string_lossy().into_owned(),
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        service.mark_error("radio requires restore").await;
        let backup = new_network_backup(20);

        assert!(matches!(
            service
                .restore_network(RestoreZigbeeNetworkInput {
                    confirmation: "restore".into(),
                    backup: backup.clone(),
                })
                .await,
            Err(RestoreNetworkError::ConfirmationRequired)
        ));
        service
            .restore_network(RestoreZigbeeNetworkInput {
                confirmation: RESTORE_NETWORK_CONFIRMATION.into(),
                backup,
            })
            .await
            .expect("confirmed restore");
        assert!(matches!(
            service.take_network_startup().await,
            Some(NetworkStartup::Restore(_))
        ));
        std::fs::remove_file(backup_path).expect("remove test backup");
    }

    #[tokio::test]
    async fn healthy_or_disabled_radios_cannot_be_reformed() {
        let (realtime, _) = broadcast::channel(4);
        let disabled = ZigbeeService::new(&ZigbeeConfig::default(), realtime.clone());
        assert!(matches!(
            disabled.create_network(FORM_NETWORK_CONFIRMATION).await,
            Err(CreateNetworkError::Disabled)
        ));

        let healthy = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        healthy.mark_ready().await;
        assert!(matches!(
            healthy.create_network(FORM_NETWORK_CONFIRMATION).await,
            Err(CreateNetworkError::ControllerNotFailed)
        ));
    }

    #[tokio::test]
    async fn validates_commissioning_window_before_contacting_radio() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert!(matches!(
            service.start_commissioning(255).await,
            Err(StartCommissioningError::InvalidDuration)
        ));
    }

    #[tokio::test]
    async fn commissioning_uses_the_coordinator_command_boundary() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        let (commands, mut receiver) = mpsc::channel(1);
        service.set_commands(Some(commands)).await;
        tokio::spawn(async move {
            let Some(Command::PermitJoin { seconds, response }) = receiver.recv().await else {
                return;
            };
            assert_eq!(seconds, 120);
            let _ = response.send(Ok(Utc::now() + chrono::Duration::seconds(120)));
        });

        let status = service
            .start_commissioning(120)
            .await
            .expect("pairing opens");
        assert_eq!(status.state, ZigbeeControllerState::Commissioning);
        assert!(status.session_id.is_some());
        assert!(status.permit_join_until.is_some());
    }
}

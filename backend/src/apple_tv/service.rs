use super::{
    AppleTvControllerState, AppleTvControllerStatus, AppleTvForgetInput, AppleTvPairFinishResult,
    AppleTvPairStartResult,
};
use crate::{config::AppleTvConfig, domain::RealtimeEvent};
use std::{collections::HashMap, sync::Arc};
use thiserror::Error;
use tokio::sync::{RwLock, broadcast, mpsc, oneshot};

pub(crate) enum ControllerRequest {
    PairStart {
        identifier: String,
        protocol: String,
        response: oneshot::Sender<Result<AppleTvPairStartResult, String>>,
    },
    PairFinish {
        session_id: String,
        pin: String,
        response: oneshot::Sender<Result<AppleTvPairFinishResult, String>>,
    },
    Forget {
        input: AppleTvForgetInput,
        response: oneshot::Sender<Result<(), String>>,
    },
    Command {
        identifier: String,
        command: haven_apple_tv::Command,
        response: oneshot::Sender<Result<(), String>>,
    },
}

#[derive(Debug, Error)]
pub enum AppleTvError {
    #[error("the native Apple TV controller is not running")]
    Unavailable,
    #[error("Apple TV request failed: {0}")]
    Request(String),
}

#[derive(Clone)]
pub struct AppleTvService {
    pub(super) state: Arc<RwLock<AppleTvControllerState>>,
    pub(super) devices: Arc<RwLock<HashMap<String, super::AppleTvDevice>>>,
    pub(super) snapshots: Arc<RwLock<HashMap<String, super::AppleTvState>>>,
    sender: mpsc::UnboundedSender<ControllerRequest>,
    pub(super) realtime: broadcast::Sender<RealtimeEvent>,
}

impl AppleTvService {
    pub fn new(
        config: &AppleTvConfig,
        realtime: broadcast::Sender<RealtimeEvent>,
    ) -> (Self, mpsc::UnboundedReceiver<ControllerRequest>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        let state = if config.enabled {
            AppleTvControllerState {
                enabled: true,
                status: AppleTvControllerStatus::Starting,
                detail: "Starting Haven's native Apple TV controller.".into(),
                devices: Vec::new(),
            }
        } else {
            AppleTvControllerState::disabled()
        };
        (
            Self {
                state: Arc::new(RwLock::new(state)),
                devices: Arc::new(RwLock::new(HashMap::new())),
                snapshots: Arc::new(RwLock::new(HashMap::new())),
                sender,
                realtime,
            },
            receiver,
        )
    }

    pub async fn status(&self) -> AppleTvControllerState {
        self.state.read().await.clone()
    }

    pub async fn pair_start(
        &self,
        identifier: String,
        protocol: String,
    ) -> Result<AppleTvPairStartResult, AppleTvError> {
        let (response, receiver) = oneshot::channel();
        self.sender
            .send(ControllerRequest::PairStart {
                identifier,
                protocol,
                response,
            })
            .map_err(|_| AppleTvError::Unavailable)?;
        receive(receiver).await
    }

    pub async fn pair_finish(
        &self,
        session_id: String,
        pin: String,
    ) -> Result<AppleTvPairFinishResult, AppleTvError> {
        let (response, receiver) = oneshot::channel();
        self.sender
            .send(ControllerRequest::PairFinish {
                session_id,
                pin,
                response,
            })
            .map_err(|_| AppleTvError::Unavailable)?;
        receive(receiver).await
    }

    pub async fn forget(&self, input: AppleTvForgetInput) -> Result<(), AppleTvError> {
        let (response, receiver) = oneshot::channel();
        self.sender
            .send(ControllerRequest::Forget { input, response })
            .map_err(|_| AppleTvError::Unavailable)?;
        receive(receiver).await
    }

    pub async fn send_command(
        &self,
        identifier: String,
        command: haven_apple_tv::Command,
    ) -> Result<(), AppleTvError> {
        let (response, receiver) = oneshot::channel();
        self.sender
            .send(ControllerRequest::Command {
                identifier,
                command,
                response,
            })
            .map_err(|_| AppleTvError::Unavailable)?;
        receive(receiver).await
    }
}

async fn receive<T>(receiver: oneshot::Receiver<Result<T, String>>) -> Result<T, AppleTvError> {
    tokio::time::timeout(std::time::Duration::from_secs(90), receiver)
        .await
        .map_err(|_| AppleTvError::Request("request timed out".into()))?
        .map_err(|_| AppleTvError::Unavailable)?
        .map_err(AppleTvError::Request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn disabled_service_reports_an_explicit_state() {
        let (realtime, _) = broadcast::channel(4);
        let (service, _requests) = AppleTvService::new(&AppleTvConfig::default(), realtime);
        assert_eq!(
            service.status().await.status,
            AppleTvControllerStatus::Disabled
        );
    }
}

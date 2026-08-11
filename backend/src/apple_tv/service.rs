use super::{AppleTvControllerState, AppleTvControllerStatus, AppleTvDevice, AppleTvState};
use crate::config::AppleTvConfig;
use crate::domain::RealtimeEvent;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{collections::HashMap, sync::Arc};
use thiserror::Error;
use tokio::sync::{Mutex, RwLock, broadcast, mpsc, oneshot};
use uuid::Uuid;

pub(crate) struct HelperRequest {
    pub(super) request_id: String,
    pub(super) payload: Value,
    pub(super) response: oneshot::Sender<Result<Value, String>>,
}

#[derive(Debug, Error)]
pub enum AppleTvError {
    #[error("the Apple TV helper is not running")]
    Unavailable,
    #[error("Apple TV request failed: {0}")]
    Request(String),
    #[error("Apple TV returned an invalid response: {0}")]
    Response(String),
}

#[derive(Clone)]
pub struct AppleTvService {
    pub(super) state: Arc<RwLock<AppleTvControllerState>>,
    pub(super) devices: Arc<RwLock<HashMap<String, AppleTvDevice>>>,
    pub(super) snapshots: Arc<RwLock<HashMap<String, AppleTvState>>>,
    sender: mpsc::UnboundedSender<HelperRequest>,
    operation: Arc<Mutex<()>>,
    pub(super) realtime: broadcast::Sender<RealtimeEvent>,
}

impl AppleTvService {
    pub fn new(
        config: &AppleTvConfig,
        realtime: broadcast::Sender<RealtimeEvent>,
    ) -> (Self, mpsc::UnboundedReceiver<HelperRequest>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        let state = if config.enabled {
            AppleTvControllerState {
                enabled: true,
                status: AppleTvControllerStatus::Starting,
                detail: "Starting the private local Apple TV controller.".into(),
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
                operation: Arc::new(Mutex::new(())),
                realtime,
            },
            receiver,
        )
    }

    pub async fn status(&self) -> AppleTvControllerState {
        self.state.read().await.clone()
    }

    pub async fn request<T: DeserializeOwned>(&self, payload: Value) -> Result<T, AppleTvError> {
        let _operation = self.operation.lock().await;
        let request_id = Uuid::new_v4().to_string();
        let (response, receiver) = oneshot::channel();
        self.sender
            .send(HelperRequest {
                request_id,
                payload,
                response,
            })
            .map_err(|_| AppleTvError::Unavailable)?;
        let value = tokio::time::timeout(std::time::Duration::from_secs(90), receiver)
            .await
            .map_err(|_| AppleTvError::Request("request timed out".into()))?
            .map_err(|_| AppleTvError::Unavailable)?
            .map_err(AppleTvError::Request)?;
        serde_json::from_value(value).map_err(|error| AppleTvError::Response(error.to_string()))
    }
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

    #[tokio::test]
    async fn requests_are_correlated_and_typed() {
        let (realtime, _) = broadcast::channel(4);
        let (service, mut requests) = AppleTvService::new(&AppleTvConfig::default(), realtime);
        tokio::spawn(async move {
            let request = requests.recv().await.expect("request");
            assert!(!request.request_id.is_empty());
            request
                .response
                .send(Ok(
                    serde_json::json!({"paired":true,"remaining_protocols":[]}),
                ))
                .expect("response");
        });
        let result: super::super::AppleTvPairFinishResult = service
            .request(serde_json::json!({"action":"pair_finish"}))
            .await
            .expect("typed response");
        assert!(result.paired);
    }
}

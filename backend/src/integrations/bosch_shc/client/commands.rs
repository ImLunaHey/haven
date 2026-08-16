use reqwest::Method;
use serde_json::json;

use super::{BoschShcError, Client, controller_identity, domain_device};
use crate::integrations::bosch_shc::{Command, DeviceSnapshot, ServiceSnapshot};

impl Client {
    pub async fn command(&self, command: &Command) -> Result<DeviceSnapshot, BoschShcError> {
        match command {
            Command::ServiceState {
                device_id,
                service_id,
                state,
            } => self.command_service(device_id, service_id, state).await,
            Command::IntrusionAction(action, body) => {
                self.command_intrusion(action, body.as_ref()).await
            }
            Command::WaterAlarmMute => self.command_water_alarm().await,
        }
    }

    async fn command_service(
        &self,
        device_id: &str,
        service_id: &str,
        state: &serde_json::Value,
    ) -> Result<DeviceSnapshot, BoschShcError> {
        let path = format!(
            "devices/{}/services/{}/state",
            urlencoding::encode(device_id),
            urlencoding::encode(service_id)
        );
        self.request_json(Method::PUT, &path, Some(state)).await?;
        let confirmed = self.request_json(Method::GET, &path, None).await?;
        let info = self
            .request_json(
                Method::GET,
                &format!("devices/{}", urlencoding::encode(device_id)),
                None,
            )
            .await?;
        let identity = self.identity().await?;
        let mut device = DeviceSnapshot::from_value(&self.config_id, &identity, &info)?;
        device.services.insert(
            service_id.into(),
            ServiceSnapshot {
                id: service_id.into(),
                state: confirmed,
            },
        );
        Ok(device)
    }

    async fn command_intrusion(
        &self,
        action: &str,
        body: Option<&serde_json::Value>,
    ) -> Result<DeviceSnapshot, BoschShcError> {
        self.request_json(Method::POST, &format!("intrusion/actions/{action}"), body)
            .await?;
        let identity = self.identity().await?;
        let state = self
            .request_json(Method::GET, "intrusion/states/system", None)
            .await?;
        Ok(domain_device(
            &self.config_id,
            &identity,
            "intrusion-system",
            "Intrusion alarm",
            "IntrusionSystem",
            state,
        ))
    }

    async fn command_water_alarm(&self) -> Result<DeviceSnapshot, BoschShcError> {
        self.request_json(Method::POST, "wateralarm/actions/mute", Some(&json!({})))
            .await?;
        let identity = self.identity().await?;
        let state = self.request_json(Method::GET, "wateralarm", None).await?;
        Ok(domain_device(
            &self.config_id,
            &identity,
            "water-alarm-system",
            "Water alarm",
            "WaterAlarmSystem",
            state,
        ))
    }

    async fn identity(&self) -> Result<String, BoschShcError> {
        controller_identity(&self.request_json(Method::GET, "information", None).await?).ok_or_else(
            || BoschShcError::InvalidResponse("controller identity is unavailable".into()),
        )
    }
}

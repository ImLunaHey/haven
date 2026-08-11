use matter_controller::{MatterController, NetworkCredentials, ThreadDataset, WiFiCredentials};

use super::{MatterService, MatterServiceError, status_for_config};
use crate::{
    config::MatterConfig,
    matter::{
        MatterCommissionInput, MatterCommissionTransport, MatterCommissioningStatus,
        MatterControllerState,
    },
};

impl MatterService {
    pub async fn commission(
        &self,
        input: MatterCommissionInput,
    ) -> Result<MatterCommissioningStatus, MatterServiceError> {
        validate_input(&input)?;
        let _operation = self.operation.lock().await;
        let controller = self
            .controller
            .read()
            .await
            .clone()
            .ok_or(MatterServiceError::ControllerUnavailable)?;
        let config = self.active_config.read().await.clone();
        let nodes = self.status.read().await.commissioned_nodes.clone();
        *self.status.write().await = status_for_config(
            &config,
            MatterControllerState::Commissioning,
            "Pairing securely with the device. Keep it powered and nearby.",
            nodes,
        );

        match commission_node(&controller, &config, input).await {
            Ok(info) => {
                let status = self
                    .refresh_ready(
                        &controller,
                        "Device commissioned onto Haven's local fabric.",
                    )
                    .await?;
                self.start_monitor(controller, info);
                Ok(status)
            }
            Err(error) => self.commission_failed(&config, error).await,
        }
    }

    async fn refresh_ready(
        &self,
        controller: &MatterController,
        detail: &str,
    ) -> Result<MatterCommissioningStatus, MatterServiceError> {
        let nodes = controller
            .nodes()
            .await
            .map_err(|error| MatterServiceError::Commissioning(error.to_string()))?
            .into_iter()
            .map(super::node_summary)
            .collect();
        let config = self.active_config.read().await.clone();
        let status = status_for_config(&config, MatterControllerState::Ready, detail, nodes);
        *self.status.write().await = status.clone();
        Ok(status)
    }

    async fn commission_failed(
        &self,
        config: &MatterConfig,
        error: MatterServiceError,
    ) -> Result<MatterCommissioningStatus, MatterServiceError> {
        let nodes = self.status.read().await.commissioned_nodes.clone();
        *self.status.write().await = status_for_config(
            config,
            MatterControllerState::Ready,
            &format!("The last commissioning attempt failed: {error}"),
            nodes,
        );
        Err(error)
    }
}

fn validate_input(input: &MatterCommissionInput) -> Result<(), MatterServiceError> {
    let setup_code = input.setup_code.trim();
    let label = input.label.trim();
    if setup_code.is_empty() || setup_code.len() > 512 || label.is_empty() || label.len() > 80 {
        return Err(MatterServiceError::InvalidInput);
    }
    Ok(())
}

async fn commission_node(
    controller: &MatterController,
    config: &MatterConfig,
    input: MatterCommissionInput,
) -> Result<matter_controller::NodeInfo, MatterServiceError> {
    let setup_code = input.setup_code.trim();
    let label = Some(input.label.trim().to_owned());
    let result = match input.transport {
        MatterCommissionTransport::Ip => controller.commission(setup_code, label).await,
        MatterCommissionTransport::BleThread => {
            let dataset = thread_dataset(config)?;
            controller
                .commission_ble(setup_code, NetworkCredentials::Thread(dataset), label)
                .await
        }
        MatterCommissionTransport::BleWifi => {
            if config.wifi_ssid.is_empty() {
                return Err(MatterServiceError::WifiCredentialsMissing);
            }
            controller
                .commission_ble(
                    setup_code,
                    NetworkCredentials::WiFi(WiFiCredentials {
                        ssid: config.wifi_ssid.as_bytes().to_vec(),
                        credentials: config.wifi_password.as_bytes().to_vec(),
                    }),
                    label,
                )
                .await
        }
    };
    result.map_err(|error| MatterServiceError::Commissioning(error.to_string()))
}

fn thread_dataset(config: &MatterConfig) -> Result<ThreadDataset, MatterServiceError> {
    let bytes = hex::decode(config.thread_dataset_hex.trim())
        .map_err(|_| MatterServiceError::ThreadCredentialsMissing)?;
    if bytes.is_empty() {
        return Err(MatterServiceError::ThreadCredentialsMissing);
    }
    ThreadDataset::new(bytes).map_err(|error| {
        MatterServiceError::Commissioning(format!("invalid Thread operational dataset: {error}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commissioning_rejects_empty_and_oversized_identity() {
        let mut input = MatterCommissionInput {
            setup_code: String::new(),
            label: "Lamp".into(),
            transport: MatterCommissionTransport::Ip,
        };
        assert!(matches!(
            validate_input(&input),
            Err(MatterServiceError::InvalidInput)
        ));
        input.setup_code = "code".into();
        input.label = "x".repeat(81);
        assert!(matches!(
            validate_input(&input),
            Err(MatterServiceError::InvalidInput)
        ));
    }
}

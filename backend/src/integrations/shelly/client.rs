use super::{ComponentBatch, DeviceInfo, gen1, rpc::RpcClient};
use crate::{
    config::{ShellyConfig, ShellyDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

#[derive(Clone)]
pub struct ShellyClient {
    transport: Transport,
}

#[derive(Clone)]
enum Transport {
    Gen1(gen1::Gen1Client),
    Rpc(RpcClient),
}

impl ShellyClient {
    pub async fn connect(device: &ShellyDeviceConfig, config: &ShellyConfig) -> Result<Self> {
        let gen1 = gen1::Gen1Client::new(device, config)?;
        let info = gen1.device_info().await?;
        match info.r#gen {
            1 => Ok(Self {
                transport: Transport::Gen1(gen1),
            }),
            generation if generation >= 2 => Ok(Self {
                transport: Transport::Rpc(RpcClient::new(device, config)?),
            }),
            generation => anyhow::bail!("unsupported Shelly generation {generation}"),
        }
    }

    pub fn supports_rpc_notifications(&self) -> bool {
        matches!(self.transport, Transport::Rpc(_))
    }

    pub fn is_gen1(&self) -> bool {
        matches!(self.transport, Transport::Gen1(_))
    }

    pub async fn observe(
        &self,
        configured: &ShellyDeviceConfig,
    ) -> Result<(DeviceInfo, Vec<ComponentBatch>)> {
        match &self.transport {
            Transport::Gen1(client) => client.observe(configured).await,
            Transport::Rpc(client) => {
                let info = client
                    .call("Shelly.GetDeviceInfo", Value::Null)
                    .await
                    .context("Shelly.GetDeviceInfo failed")?;
                let info: DeviceInfo =
                    serde_json::from_value(info).context("invalid Shelly device info")?;
                ensure!(
                    info.r#gen >= 2,
                    "Shelly Gen{} is not an RPC device",
                    info.r#gen
                );
                let status = client
                    .call("Shelly.GetStatus", Value::Null)
                    .await
                    .context("Shelly.GetStatus failed")?;
                let config = client
                    .call("Shelly.GetConfig", Value::Null)
                    .await
                    .context("Shelly.GetConfig failed")?;
                Ok((
                    info,
                    super::components::map_components(
                        &configured.id,
                        &configured.name,
                        &status,
                        &config,
                    ),
                ))
            }
        }
    }

    pub async fn command(
        &self,
        component: &str,
        kind: &CapabilityKind,
        value: &CapabilityValue,
    ) -> Result<()> {
        match &self.transport {
            Transport::Gen1(client) => client.command(component, kind, value).await,
            Transport::Rpc(client) => {
                super::commands::execute(client, component, kind, value).await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_generation_exposes_notification_transport() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ShellyClient>();
    }
}

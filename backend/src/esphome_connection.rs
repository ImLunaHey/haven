use crate::{
    config::{EspHomeConfig, EspHomeDeviceConfig},
    integrations::esphome::{self, Entity},
};
use anyhow::{Context, Result};
use esphome_native_api::{
    esphomeapi::EspHomeApi,
    parser::ProtoMessage,
    proto::{DeviceInfoRequest, DeviceInfoResponse, ListEntitiesRequest},
};
use tokio::{
    net::TcpStream,
    sync::{broadcast, mpsc},
    time::{Duration, timeout},
};

pub(crate) struct EspHomeSession {
    pub(crate) sender: mpsc::Sender<ProtoMessage>,
    pub(crate) receiver: broadcast::Receiver<ProtoMessage>,
    pub(crate) info: Option<DeviceInfoResponse>,
    pub(crate) entities: Vec<Entity>,
}

pub(crate) async fn open(
    config: &EspHomeConfig,
    device: &EspHomeDeviceConfig,
) -> Result<EspHomeSession> {
    let endpoint = format!("{}:{}", device.host, device.port);
    let stream = timeout(
        Duration::from_secs(config.connect_timeout_seconds),
        TcpStream::connect(&endpoint),
    )
    .await
    .context("ESPHome TCP connection timed out")??;
    stream
        .set_nodelay(true)
        .context("could not configure ESPHome socket")?;
    let api = api(device)?;
    let connection = timeout(
        Duration::from_secs(config.connect_timeout_seconds),
        api.start(stream),
    )
    .await
    .context("ESPHome API handshake timed out")??;
    let sender = connection.sender();
    let mut receiver = connection.receiver();
    sender
        .send(ProtoMessage::DeviceInfoRequest(DeviceInfoRequest {}))
        .await
        .context("could not request ESPHome device info")?;
    sender
        .send(ProtoMessage::ListEntitiesRequest(ListEntitiesRequest {}))
        .await
        .context("could not request ESPHome entities")?;
    let (info, entities) = discover(&mut receiver, config.connect_timeout_seconds).await?;
    anyhow::ensure!(
        !entities.is_empty(),
        "ESPHome node exposed no supported entities"
    );
    Ok(EspHomeSession {
        sender,
        receiver,
        info,
        entities,
    })
}

fn api(device: &EspHomeDeviceConfig) -> Result<EspHomeApi> {
    if device.encryption_key.is_empty() {
        return Ok(EspHomeApi::builder().name("Haven".into()).build()?);
    }
    Ok(EspHomeApi::builder()
        .name("Haven".into())
        .encryption_key(device.encryption_key.clone())
        .build()?)
}

async fn discover(
    receiver: &mut broadcast::Receiver<ProtoMessage>,
    timeout_seconds: u64,
) -> Result<(Option<DeviceInfoResponse>, Vec<Entity>)> {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(timeout_seconds);
    let mut info = None;
    let mut entities = Vec::new();
    loop {
        let message = tokio::time::timeout_at(deadline, receiver.recv())
            .await
            .context("ESPHome entity discovery timed out")??;
        match &message {
            ProtoMessage::DeviceInfoResponse(value) => info = Some(value.clone()),
            ProtoMessage::ListEntitiesDoneResponse(_) => break,
            _ => {
                if let Some(entity) = esphome::entity_from_message(&message) {
                    entities.push(entity);
                }
            }
        }
    }
    Ok((info, entities))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_plaintext_and_encrypted_clients() {
        let plain = EspHomeDeviceConfig::default();
        assert!(api(&plain).is_ok());
        let encrypted = EspHomeDeviceConfig {
            encryption_key: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".into(),
            ..plain
        };
        assert!(api(&encrypted).is_ok());
    }
}

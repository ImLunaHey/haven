use std::{fs::File, path::PathBuf};

use apis_saltans_coordinator::{OtaImage, ParseImage};
use chrono::Utc;
use tokio::sync::oneshot;
use uuid::Uuid;

use super::{Command, ZigbeeService, network_backup::persist_bytes_sync};
use crate::domain::{ZigbeeOtaState, ZigbeeOtaStatus};

const MAX_OTA_IMAGE_BYTES: usize = 64 * 1024 * 1024;

impl ZigbeeService {
    pub async fn ota_status(&self, address: &str) -> ZigbeeOtaStatus {
        self.ota_statuses
            .read()
            .await
            .get(address)
            .cloned()
            .unwrap_or_else(idle_status)
    }

    pub async fn schedule_ota(
        &self,
        address: &str,
        bytes: Vec<u8>,
    ) -> Result<ZigbeeOtaStatus, String> {
        validate_size(bytes.len())?;
        let target = self
            .targets
            .read()
            .await
            .get(address)
            .cloned()
            .ok_or_else(|| "the Zigbee device has not announced since Haven started".to_owned())?;
        if target.ota_endpoint.is_none() {
            return Err("the Zigbee device does not advertise OTA upgrade support".into());
        }
        if self.ota_cancellations.lock().await.contains_key(address) {
            return Err("a firmware update is already active for this device".into());
        }
        let storage = self.ota_storage.read().await.clone();
        let image_path = storage.join(format!("{}.ota", Uuid::new_v4()));
        persist_image(image_path.clone(), bytes).await?;
        let (image, status) = match parse_image(image_path.clone()).await {
            Ok(parsed) => parsed,
            Err(error) => {
                let _ = tokio::fs::remove_file(&image_path).await;
                return Err(error);
            }
        };
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or_else(|| "the Zigbee coordinator is not ready".to_owned())?;
        let (response, result) = oneshot::channel();
        if sender
            .send(Command::StartOta {
                address: address.to_owned(),
                image: Box::new(image),
                image_path: image_path.clone(),
                status: status.clone(),
                response,
            })
            .await
            .is_err()
        {
            let _ = tokio::fs::remove_file(&image_path).await;
            return Err("the Zigbee coordinator stopped".into());
        }
        match result.await {
            Ok(Ok(())) => Ok(status),
            Ok(Err(error)) => {
                let _ = tokio::fs::remove_file(&image_path).await;
                Err(error)
            }
            Err(_) => {
                let _ = tokio::fs::remove_file(&image_path).await;
                Err("the Zigbee coordinator stopped".into())
            }
        }
    }

    pub async fn cancel_ota(&self, address: &str) -> Result<ZigbeeOtaStatus, String> {
        let cancellation = self
            .ota_cancellations
            .lock()
            .await
            .remove(address)
            .ok_or_else(|| "there is no active firmware update for this device".to_owned())?;
        let _ = cancellation.send(());
        Ok(self.ota_status(address).await)
    }
}

pub(super) fn idle_status() -> ZigbeeOtaStatus {
    ZigbeeOtaStatus {
        state: ZigbeeOtaState::Idle,
        description: None,
        manufacturer_code: None,
        image_type: None,
        file_version: None,
        bytes_total: None,
        progress_percent: None,
        detail: "No firmware update is active.".into(),
        updated_at: Utc::now(),
    }
}

pub(super) fn validate_size(bytes: usize) -> Result<(), String> {
    if bytes < 56 {
        return Err("the OTA image is too small to contain a Zigbee header".into());
    }
    if bytes > MAX_OTA_IMAGE_BYTES {
        return Err("the OTA image exceeds the 64 MiB safety limit".into());
    }
    Ok(())
}

pub(super) async fn persist_image(path: PathBuf, bytes: Vec<u8>) -> Result<(), String> {
    tokio::task::spawn_blocking(move || persist_bytes_sync(&path, &bytes))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

pub(super) async fn parse_image(path: PathBuf) -> Result<(OtaImage, ZigbeeOtaStatus), String> {
    tokio::task::spawn_blocking(move || {
        let image = File::open(&path)
            .map_err(|error| format!("could not open OTA image: {error}"))?
            .parse()
            .map_err(|error| format!("invalid Zigbee OTA image: {error}"))?;
        let status = offered_status(&image);
        Ok((image, status))
    })
    .await
    .map_err(|error| error.to_string())?
}

fn offered_status(image: &OtaImage) -> ZigbeeOtaStatus {
    let id = image.id();
    let description = image.header_string().as_str().trim().to_owned();
    ZigbeeOtaStatus {
        state: ZigbeeOtaState::Offered,
        description: (!description.is_empty()).then_some(description),
        manufacturer_code: Some(id.manufacturer_code()),
        image_type: Some(id.image_type()),
        file_version: Some(id.file_version()),
        bytes_total: u64::try_from(image.len()).ok(),
        progress_percent: None,
        detail: "The validated image is offered locally. The device controls when transfer begins."
            .into(),
        updated_at: Utc::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn validates_headers_before_offering_images() {
        let image_path = std::env::temp_dir().join(format!("haven-ota-{}.ota", Uuid::new_v4()));
        let mut bytes = Vec::with_capacity(56);
        bytes.extend_from_slice(&0x0bee_f11e_u32.to_le_bytes());
        bytes.extend_from_slice(&0x0100_u16.to_le_bytes());
        bytes.extend_from_slice(&56_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0x1234_u16.to_le_bytes());
        bytes.extend_from_slice(&0x0001_u16.to_le_bytes());
        bytes.extend_from_slice(&0x0102_0304_u32.to_le_bytes());
        bytes.extend_from_slice(&2_u16.to_le_bytes());
        let mut description = [0_u8; 32];
        description[..10].copy_from_slice(b"Haven test");
        bytes.extend_from_slice(&description);
        bytes.extend_from_slice(&56_u32.to_le_bytes());
        assert_eq!(bytes.len(), 56);

        persist_image(image_path.clone(), bytes)
            .await
            .expect("write test OTA image");
        let (image, status) = parse_image(image_path.clone())
            .await
            .expect("parse valid OTA image");
        assert_eq!(status.state, ZigbeeOtaState::Offered);
        assert_eq!(status.description.as_deref(), Some("Haven test"));
        assert_eq!(status.manufacturer_code, Some(0x1234));
        assert_eq!(status.file_version, Some(0x0102_0304));
        drop(image);
        std::fs::remove_file(image_path).expect("remove test OTA image");
    }

    #[test]
    fn rejects_oversized_and_truncated_uploads() {
        assert!(validate_size(55).is_err());
        assert!(validate_size(MAX_OTA_IMAGE_BYTES + 1).is_err());
        assert!(validate_size(56).is_ok());
    }
}

use std::{fs::File, path::PathBuf};

use apis_saltans_coordinator::{OtaImage, ParseImage};
use chrono::Utc;

use super::network_backup::persist_bytes_sync;
use crate::domain::{ZigbeeOtaState, ZigbeeOtaStatus};

const MAX_OTA_IMAGE_BYTES: usize = 64 * 1024 * 1024;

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
    use uuid::Uuid;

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

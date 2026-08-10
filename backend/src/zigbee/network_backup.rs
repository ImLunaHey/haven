use std::{
    io::Write,
    path::{Path, PathBuf},
};

use ezsp::NetworkCredentials;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::domain::ZigbeeNetworkBackup;

#[derive(Debug, thiserror::Error)]
pub enum NetworkBackupError {
    #[error("backup file is unavailable: {0}")]
    Io(String),
    #[error("backup file is invalid: {0}")]
    Invalid(String),
}

pub(super) fn new_network_backup(channel: u8) -> ZigbeeNetworkBackup {
    let mut extended_pan_id: [u8; 8] = rand::random();
    let mut trust_center_eui64: [u8; 8] = rand::random();
    for identifier in [&mut extended_pan_id, &mut trust_center_eui64] {
        identifier[0] = (identifier[0] & !0x01) | 0x02;
    }
    let mut backup = ZigbeeNetworkBackup {
        format: "haven-zigbee-network".into(),
        version: 1,
        created_at: chrono::Utc::now(),
        channel,
        extended_pan_id: hex::encode(extended_pan_id),
        pan_id: random_pan_id(),
        trust_center_eui64: hex::encode(trust_center_eui64),
        network_key: hex::encode(rand::random::<[u8; 16]>()),
        checksum: String::new(),
    };
    backup.checksum = network_backup_checksum(&backup);
    backup
}

fn random_pan_id() -> u16 {
    loop {
        let candidate: u16 = rand::random();
        if candidate != u16::MAX {
            return candidate;
        }
    }
}

fn network_backup_checksum(backup: &ZigbeeNetworkBackup) -> String {
    let mut digest = Sha256::new();
    digest.update(backup.format.as_bytes());
    digest.update(backup.version.to_le_bytes());
    digest.update(backup.created_at.timestamp_millis().to_le_bytes());
    digest.update([backup.channel]);
    digest.update(backup.extended_pan_id.as_bytes());
    digest.update(backup.pan_id.to_le_bytes());
    digest.update(backup.trust_center_eui64.as_bytes());
    digest.update(backup.network_key.as_bytes());
    hex::encode(digest.finalize())
}

pub(super) fn network_fingerprint(backup: &ZigbeeNetworkBackup) -> String {
    network_backup_checksum(backup)[..12].to_ascii_uppercase()
}

pub(super) fn validate_network_backup(backup: &ZigbeeNetworkBackup) -> Result<(), String> {
    if backup.format != "haven-zigbee-network" || backup.version != 1 {
        return Err("unsupported format or version".into());
    }
    if !(11..=26).contains(&backup.channel) || backup.pan_id == u16::MAX {
        return Err("channel or PAN ID is outside the Zigbee range".into());
    }
    decode_backup_bytes::<8>(&backup.extended_pan_id, "extended PAN ID")?;
    decode_backup_bytes::<8>(&backup.trust_center_eui64, "trust-center EUI-64")?;
    decode_backup_bytes::<16>(&backup.network_key, "network key")?;
    if backup.checksum != network_backup_checksum(backup) {
        return Err("checksum does not match the network credentials".into());
    }
    Ok(())
}

fn decode_backup_bytes<const N: usize>(value: &str, label: &str) -> Result<[u8; N], String> {
    let decoded = hex::decode(value).map_err(|_| format!("{label} is not hexadecimal"))?;
    decoded
        .try_into()
        .map_err(|_| format!("{label} must contain exactly {N} bytes"))
}

pub(super) fn network_credentials(
    backup: &ZigbeeNetworkBackup,
) -> Result<NetworkCredentials, String> {
    validate_network_backup(backup)?;
    Ok(NetworkCredentials::new(
        decode_backup_bytes::<8>(&backup.extended_pan_id, "extended PAN ID")?.into(),
        backup.pan_id,
        decode_backup_bytes::<8>(&backup.trust_center_eui64, "trust-center EUI-64")?.into(),
        decode_backup_bytes::<16>(&backup.network_key, "network key")?,
    ))
}

pub(super) async fn persist_network_backup(
    path: PathBuf,
    backup: ZigbeeNetworkBackup,
) -> Result<(), NetworkBackupError> {
    validate_network_backup(&backup).map_err(NetworkBackupError::Invalid)?;
    let document = serde_json::to_vec_pretty(&backup)
        .map_err(|error| NetworkBackupError::Invalid(error.to_string()))?;
    tokio::task::spawn_blocking(move || persist_bytes_sync(&path, &document))
        .await
        .map_err(|error| NetworkBackupError::Io(error.to_string()))?
}

pub(super) fn persist_bytes_sync(path: &Path, document: &[u8]) -> Result<(), NetworkBackupError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
    }
    let temporary = path.with_extension(format!("tmp-{}", Uuid::new_v4()));
    let write_result = write_and_replace(path, &temporary, document);
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    write_result
}

fn write_and_replace(
    path: &Path,
    temporary: &Path,
    document: &[u8],
) -> Result<(), NetworkBackupError> {
    let mut options = std::fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(temporary)
        .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
    file.write_all(document)
        .and_then(|()| file.sync_all())
        .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
    std::fs::rename(temporary, path).map_err(|error| NetworkBackupError::Io(error.to_string()))
}

pub(super) async fn load_network_backup(
    path: PathBuf,
) -> Result<ZigbeeNetworkBackup, NetworkBackupError> {
    let document = tokio::fs::read(&path)
        .await
        .map_err(|error| NetworkBackupError::Io(error.to_string()))?;
    let backup: ZigbeeNetworkBackup = serde_json::from_slice(&document)
        .map_err(|error| NetworkBackupError::Invalid(error.to_string()))?;
    validate_network_backup(&backup).map_err(NetworkBackupError::Invalid)?;
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_tampered_credentials() {
        let backup = new_network_backup(15);
        assert!(validate_network_backup(&backup).is_ok());
        assert!(network_credentials(&backup).is_ok());

        let mut tampered = backup;
        let replacement = if tampered.network_key.starts_with("00") {
            "ff"
        } else {
            "00"
        };
        tampered.network_key.replace_range(..2, replacement);
        assert_eq!(
            validate_network_backup(&tampered),
            Err("checksum does not match the network credentials".into())
        );
    }
}

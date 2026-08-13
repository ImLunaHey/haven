use super::{AppleTvPairFinishResult, AppleTvPairStartResult, AppleTvService, ControllerRequest};
use crate::AppState;
use haven_apple_tv::{Client, CredentialStore, Device, PairingSession};
use std::collections::HashMap;
use uuid::Uuid;

pub(super) async fn handle(
    request: ControllerRequest,
    state: &AppState,
    service: &AppleTvService,
    store: &mut CredentialStore,
    devices: &mut HashMap<String, Device>,
    pairings: &mut HashMap<String, PairingSession>,
) {
    match request {
        ControllerRequest::PairStart {
            identifier,
            protocol,
            response,
        } => {
            let _ = response.send(start_pairing(identifier, protocol, devices, pairings).await);
        }
        ControllerRequest::PairFinish {
            session_id,
            pin,
            response,
        } => {
            let _ = response.send(finish_pairing(session_id, pin, store, devices, pairings).await);
        }
        ControllerRequest::Forget { input, response } => {
            let result = forget(&input.identifier, store, devices).await;
            let _ = response.send(result);
        }
        ControllerRequest::Command {
            identifier,
            command,
            response,
        } => {
            let result = execute(&identifier, command, store, devices).await;
            if result.is_ok()
                && let Some(device) = find(devices, &identifier)
            {
                super::runtime::observe_device(state, service, store, device).await;
            }
            let _ = response.send(result);
        }
    }
}

async fn start_pairing(
    identifier: String,
    protocol: String,
    devices: &HashMap<String, Device>,
    pairings: &mut HashMap<String, PairingSession>,
) -> Result<AppleTvPairStartResult, String> {
    if !protocol.eq_ignore_ascii_case("companion") {
        return Err("AirPlay and Audio credentials were imported, but new native pairing currently starts with the Remote role".into());
    }
    let device = find(devices, &identifier)
        .cloned()
        .ok_or_else(|| "Apple TV is no longer discoverable".to_owned())?;
    let session = PairingSession::begin(device)
        .await
        .map_err(|error| error.to_string())?;
    let session_id = Uuid::new_v4().to_string();
    pairings.insert(session_id.clone(), session);
    Ok(AppleTvPairStartResult {
        session_id,
        protocol: "companion".into(),
        device_provides_pin: true,
    })
}

async fn finish_pairing(
    session_id: String,
    pin: String,
    store: &mut CredentialStore,
    devices: &mut HashMap<String, Device>,
    pairings: &mut HashMap<String, PairingSession>,
) -> Result<AppleTvPairFinishResult, String> {
    let session = pairings
        .remove(&session_id)
        .ok_or_else(|| "pairing session expired".to_owned())?;
    let device = store
        .finish_companion_pairing(session, &pin)
        .await
        .map_err(|error| error.to_string())?;
    if let Some(current) = find_mut(devices, &device.identifier) {
        store.apply_to(std::slice::from_mut(current));
    }
    let remaining_protocols = find(devices, &device.identifier)
        .map(required_protocols)
        .unwrap_or_default();
    Ok(AppleTvPairFinishResult {
        paired: true,
        remaining_protocols,
    })
}

async fn forget(
    identifier: &str,
    store: &mut CredentialStore,
    devices: &HashMap<String, Device>,
) -> Result<(), String> {
    let device = find(devices, identifier)
        .cloned()
        .ok_or_else(|| "Apple TV is no longer discoverable".to_owned())?;
    store
        .forget(&device)
        .await
        .map_err(|error| error.to_string())
}

async fn execute(
    identifier: &str,
    command: haven_apple_tv::Command,
    store: &CredentialStore,
    devices: &HashMap<String, Device>,
) -> Result<(), String> {
    let device =
        find(devices, identifier).ok_or_else(|| "Apple TV is no longer discoverable".to_owned())?;
    let mut client = Client::connect(device, store)
        .await
        .map_err(|error| error.to_string())?;
    client
        .execute(command)
        .await
        .map_err(|error| error.to_string())
}

fn find<'a>(devices: &'a HashMap<String, Device>, identifier: &str) -> Option<&'a Device> {
    devices.get(&identifier.to_ascii_lowercase()).or_else(|| {
        devices.values().find(|device| {
            device
                .identifiers
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(identifier))
        })
    })
}

fn find_mut<'a>(
    devices: &'a mut HashMap<String, Device>,
    identifier: &str,
) -> Option<&'a mut Device> {
    let key = devices
        .iter()
        .find(|(_, device)| {
            device.identifier.eq_ignore_ascii_case(identifier)
                || device
                    .identifiers
                    .iter()
                    .any(|candidate| candidate.eq_ignore_ascii_case(identifier))
        })
        .map(|(key, _)| key.clone())?;
    devices.get_mut(&key)
}

fn required_protocols(device: &Device) -> Vec<String> {
    device
        .services
        .iter()
        .filter(|service| {
            service.protocol == haven_apple_tv::Protocol::Companion
                && service.pairing == haven_apple_tv::PairingRequirement::Mandatory
                && !service.paired
        })
        .map(|service| service.protocol.as_str().to_owned())
        .collect()
}

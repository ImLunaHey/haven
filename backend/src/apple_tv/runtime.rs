use super::{
    AppleTvControllerState, AppleTvControllerStatus, AppleTvDevice, AppleTvService, AppleTvState,
    HelperMessage, HelperRequest, address, observations,
};
use crate::{
    AppState,
    config::AppleTvConfig,
    domain::RealtimeEvent,
    integration_ingest::{ingest_availability, ingest_observations_with_metadata},
};
use arc_swap::ArcSwap;
use std::{collections::HashMap, process::Stdio, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, Command},
    sync::{mpsc, oneshot},
};

pub(crate) async fn supervise(
    state: AppState,
    service: AppleTvService,
    config: Arc<ArcSwap<crate::config::Config>>,
    mut requests: mpsc::UnboundedReceiver<HelperRequest>,
) {
    loop {
        let active = config.load().apple_tv.clone();
        if !active.enabled {
            disable(&service).await;
            reject_until_enabled(&config, &active, &mut requests).await;
            continue;
        }
        set_starting(&service).await;
        if let Err(error) = run_helper(&state, &service, &config, &active, &mut requests).await {
            tracing::warn!(%error, "Apple TV controller stopped");
            set_error(&service, error).await;
        }
        wait_before_restart(&config, &active).await;
    }
}

async fn run_helper(
    state: &AppState,
    service: &AppleTvService,
    config: &Arc<ArcSwap<crate::config::Config>>,
    active: &AppleTvConfig,
    requests: &mut mpsc::UnboundedReceiver<HelperRequest>,
) -> Result<(), String> {
    protect_storage_parent(&active.storage_path)?;
    let mut child = spawn(active)?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or("Apple TV helper stdin is unavailable")?;
    let stdout = child
        .stdout
        .take()
        .ok_or("Apple TV helper stdout is unavailable")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("Apple TV helper stderr is unavailable")?;
    tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            tracing::debug!(message = %line, "Apple TV helper");
        }
    });
    let mut lines = BufReader::new(stdout).lines();
    let mut pending: HashMap<String, oneshot::Sender<Result<serde_json::Value, String>>> =
        HashMap::new();
    let mut config_tick = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            next = lines.next_line() => {
                let line = next.map_err(|error| format!("could not read helper output: {error}"))?
                    .ok_or("Apple TV helper closed its output")?;
                handle_message(state, service, &mut pending, &line).await?;
            }
            request = requests.recv() => {
                let Some(request) = request else {
                    return Err("Apple TV request channel closed".into());
                };
                write_request(&mut stdin, request, &mut pending).await?;
            }
            status = child.wait() => {
                reject_pending(&mut pending, "Apple TV helper stopped");
                return Err(match status {
                    Ok(status) => format!("Apple TV helper exited with {status}"),
                    Err(error) => format!("could not wait for Apple TV helper: {error}"),
                });
            }
            _ = config_tick.tick() => {
                if &config.load().apple_tv != active {
                    reject_pending(&mut pending, "Apple TV configuration changed");
                    let _ = child.kill().await;
                    return Ok(());
                }
            }
        }
    }
}

fn spawn(config: &AppleTvConfig) -> Result<Child, String> {
    Command::new(&config.python_command)
        .arg(&config.helper_script)
        .arg("--storage")
        .arg(&config.storage_path)
        .arg("--scan-seconds")
        .arg(config.scan_seconds.to_string())
        .arg("--search-seconds")
        .arg(config.search_seconds.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("could not start Apple TV helper: {error}"))
}

async fn write_request(
    stdin: &mut tokio::process::ChildStdin,
    request: HelperRequest,
    pending: &mut HashMap<String, oneshot::Sender<Result<serde_json::Value, String>>>,
) -> Result<(), String> {
    let mut payload = request.payload;
    let object = payload
        .as_object_mut()
        .ok_or("Apple TV helper request must be an object")?;
    object.insert(
        "request_id".into(),
        serde_json::Value::String(request.request_id.clone()),
    );
    let mut encoded = serde_json::to_vec(&payload)
        .map_err(|error| format!("could not encode Apple TV request: {error}"))?;
    encoded.push(b'\n');
    pending.insert(request.request_id, request.response);
    if let Err(error) = stdin.write_all(&encoded).await {
        reject_pending(pending, "could not write to Apple TV helper");
        return Err(format!("could not write to Apple TV helper: {error}"));
    }
    Ok(())
}

async fn handle_message(
    state: &AppState,
    service: &AppleTvService,
    pending: &mut HashMap<String, oneshot::Sender<Result<serde_json::Value, String>>>,
    line: &str,
) -> Result<(), String> {
    let message: HelperMessage = serde_json::from_str(line)
        .map_err(|error| format!("Apple TV helper returned invalid JSON: {error}"))?;
    match message {
        HelperMessage::Ready => {
            let mut status = service.state.write().await;
            status.status = AppleTvControllerStatus::Discovering;
            status.detail = "Looking for Apple TV and HomePod devices on the local network.".into();
            let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
        }
        HelperMessage::Discovery { devices } => handle_discovery(service, devices).await,
        HelperMessage::State { device } => handle_state(state, service, *device).await,
        HelperMessage::Availability {
            identifier,
            available,
            error,
        } => {
            handle_availability(state, identifier, available, error).await;
        }
        HelperMessage::DeviceError { identifier, error } => {
            tracing::debug!(%identifier, %error, "Apple media device update failed");
        }
        HelperMessage::ScanError { error } => {
            let mut status = service.state.write().await;
            status.status = AppleTvControllerStatus::Degraded;
            status.detail = format!("Apple TV discovery failed: {error}");
            let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
        }
        HelperMessage::Response {
            request_id,
            ok,
            result,
            error,
        } => {
            handle_response(pending, request_id, ok, result, error);
        }
    }
    Ok(())
}

async fn handle_discovery(service: &AppleTvService, devices: Vec<AppleTvDevice>) {
    *service.devices.write().await = devices
        .iter()
        .cloned()
        .map(|device| (device.identifier.clone(), device))
        .collect();
    let paired = devices.iter().filter(|device| device.paired).count();
    *service.state.write().await = AppleTvControllerState {
        enabled: true,
        status: if devices.is_empty() || paired > 0 {
            AppleTvControllerStatus::Ready
        } else {
            AppleTvControllerStatus::Degraded
        },
        detail: discovery_detail(devices.len(), paired),
        devices,
    };
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn handle_state(state: &AppState, service: &AppleTvService, device: AppleTvState) {
    let identifier = device.device.identifier.clone();
    service
        .snapshots
        .write()
        .await
        .insert(identifier.clone(), device.clone());
    ingest_observations_with_metadata(
        state,
        &address(&identifier),
        &device.device.name,
        "apple_tv",
        None,
        Some("Apple".into()),
        Some(device.device.model.clone()),
        observations(&device),
    )
    .await;
}

async fn handle_availability(
    state: &AppState,
    identifier: String,
    available: bool,
    error: Option<String>,
) {
    if let Some(error) = error {
        tracing::debug!(%identifier, %error, "Apple media device availability changed");
    }
    ingest_availability(state, &address(&identifier), available, "apple_tv").await;
}

fn handle_response(
    pending: &mut HashMap<String, oneshot::Sender<Result<serde_json::Value, String>>>,
    request_id: Option<String>,
    ok: bool,
    result: Option<serde_json::Value>,
    error: Option<String>,
) {
    if let Some(sender) = request_id.and_then(|id| pending.remove(&id)) {
        let response = if ok {
            Ok(result.unwrap_or(serde_json::Value::Null))
        } else {
            Err(error.unwrap_or_else(|| "Apple TV request failed".into()))
        };
        let _ = sender.send(response);
    }
}

fn discovery_detail(found: usize, paired: usize) -> String {
    match (found, paired) {
        (0, _) => "No Apple TV or HomePod devices answered on this network segment.".into(),
        (found, 0) => format!(
            "Found {found} Apple media device{} waiting for pairing.",
            if found == 1 { "" } else { "s" }
        ),
        (found, paired) => format!(
            "Found {found} Apple media device{}; {paired} can stream live state.",
            if found == 1 { "" } else { "s" }
        ),
    }
}

fn protect_storage_parent(path: &str) -> Result<(), String> {
    let path = std::path::Path::new(path);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("could not create Apple TV storage directory: {error}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700)).map_err(
                |error| format!("could not protect Apple TV storage directory: {error}"),
            )?;
        }
    }
    Ok(())
}

fn reject_pending(
    pending: &mut HashMap<String, oneshot::Sender<Result<serde_json::Value, String>>>,
    reason: &str,
) {
    for (_, sender) in pending.drain() {
        let _ = sender.send(Err(reason.into()));
    }
}

async fn disable(service: &AppleTvService) {
    service.devices.write().await.clear();
    service.snapshots.write().await.clear();
    *service.state.write().await = AppleTvControllerState::disabled();
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn set_starting(service: &AppleTvService) {
    let devices = service.state.read().await.devices.clone();
    *service.state.write().await = AppleTvControllerState {
        enabled: true,
        status: AppleTvControllerStatus::Starting,
        detail: "Starting the private local Apple TV controller.".into(),
        devices,
    };
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn set_error(service: &AppleTvService, error: String) {
    let mut state = service.state.write().await;
    state.enabled = true;
    state.status = AppleTvControllerStatus::Error;
    state.detail = error;
    let _ = service.realtime.send(RealtimeEvent::AppleTvChanged);
}

async fn reject_until_enabled(
    config: &Arc<ArcSwap<crate::config::Config>>,
    current: &AppleTvConfig,
    requests: &mut mpsc::UnboundedReceiver<HelperRequest>,
) {
    loop {
        tokio::select! {
            request = requests.recv() => {
                if let Some(request) = request {
                    let _ = request.response.send(Err("Apple TV integration is disabled".into()));
                }
            }
            _ = tokio::time::sleep(Duration::from_secs(1)) => {
                if &config.load().apple_tv != current {
                    return;
                }
            }
        }
    }
}

async fn wait_before_restart(
    config: &Arc<ArcSwap<crate::config::Config>>,
    current: &AppleTvConfig,
) {
    for _ in 0..3 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if &config.load().apple_tv != current {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_summary_distinguishes_pairing_from_live_state() {
        assert!(discovery_detail(3, 2).contains("2 can stream live state"));
        assert!(discovery_detail(1, 0).contains("waiting for pairing"));
    }

    #[test]
    fn helper_requests_receive_a_correlation_identifier() {
        let (response, _receiver) = oneshot::channel();
        let request = HelperRequest {
            request_id: "request-1".into(),
            payload: serde_json::json!({"action":"scan"}),
            response,
        };
        let mut payload = request.payload;
        payload
            .as_object_mut()
            .expect("object")
            .insert("request_id".into(), request.request_id.into());
        assert_eq!(payload["request_id"], "request-1");
    }
}

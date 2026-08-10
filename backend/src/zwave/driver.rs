use std::{path::Path, process::Stdio, sync::Arc, time::Duration};

use arc_swap::ArcSwap;
use serde_json::json;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::{Child, ChildStderr, ChildStdin, ChildStdout, Command},
    task::JoinHandle,
};

use super::{ZWaveError, ZWaveService, events, status_for_config};
use crate::config::{Config, ZWaveConfig};

pub async fn supervise(service: ZWaveService, config: Arc<ArcSwap<Config>>) {
    let mut reconnect_delay = Duration::from_secs(1);
    loop {
        let current = config.load().zwave.clone();
        *service.active_config.write().await = current.clone();
        if !current.enabled {
            service.set_disabled(&current).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
            reconnect_delay = Duration::from_secs(1);
            continue;
        }
        match run(service.clone(), current.clone(), config.clone()).await {
            Ok(DriverExit::ConfigChanged) => reconnect_delay = Duration::from_secs(1),
            Ok(DriverExit::Stopped) => {
                service
                    .set_error("The Z-Wave driver stopped unexpectedly.")
                    .await;
                tokio::time::sleep(reconnect_delay).await;
                reconnect_delay = (reconnect_delay * 2).min(Duration::from_secs(30));
            }
            Err(error) => {
                tracing::warn!(%error, "Z-Wave controller unavailable");
                service.set_error(&error.to_string()).await;
                tokio::time::sleep(reconnect_delay).await;
                reconnect_delay = (reconnect_delay * 2).min(Duration::from_secs(30));
            }
        }
    }
}

enum DriverExit {
    ConfigChanged,
    Stopped,
}

async fn run(
    service: ZWaveService,
    active: ZWaveConfig,
    config: Arc<ArcSwap<Config>>,
) -> Result<DriverExit, ZWaveError> {
    prepare_storage(&active).await?;
    {
        let mut status = service.status.write().await;
        *status = status_for_config(&active);
        status.state = crate::domain::ZWaveControllerState::Starting;
        status.detail = format!("Opening {} securely…", active.serial_port);
    }
    service.targets.write().await.clear();
    service.mark_all_unavailable().await;
    service.node_addresses.write().await.clear();
    let DriverProcess {
        child,
        stdin,
        stdout,
        stderr,
    } = start_process(&active)?;
    *service.writer.lock().await = Some(stdin);
    let reader = spawn_event_reader(service.clone(), stdout);
    spawn_log_reader(stderr);
    configure(&service, &active).await?;
    monitor(child, reader, service, active, config).await
}

async fn prepare_storage(config: &ZWaveConfig) -> Result<(), ZWaveError> {
    tokio::fs::create_dir_all(&config.cache_dir)
        .await
        .map_err(|error| ZWaveError::Driver(error.to_string()))?;
    if let Some(parent) = Path::new(&config.network_backup).parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| ZWaveError::Driver(error.to_string()))?;
    }
    Ok(())
}

struct DriverProcess {
    child: Child,
    stdin: ChildStdin,
    stdout: ChildStdout,
    stderr: ChildStderr,
}

fn start_process(config: &ZWaveConfig) -> Result<DriverProcess, ZWaveError> {
    let mut child = Command::new(&config.node_command)
        .arg(&config.driver_script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| ZWaveError::Driver(error.to_string()))?;
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| ZWaveError::Driver("driver stdin is unavailable".into()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ZWaveError::Driver("driver stdout is unavailable".into()))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| ZWaveError::Driver("driver stderr is unavailable".into()))?;
    Ok(DriverProcess {
        child,
        stdin,
        stdout,
        stderr,
    })
}

fn spawn_event_reader(service: ZWaveService, stdout: ChildStdout) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            match serde_json::from_str(&line) {
                Ok(message) => events::process_message(&service, message).await,
                Err(error) => tracing::warn!(%error, "invalid Z-Wave driver message"),
            }
        }
    })
}

fn spawn_log_reader(stderr: ChildStderr) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            tracing::debug!(message = %line, "Z-Wave driver");
        }
    });
}

async fn configure(service: &ZWaveService, config: &ZWaveConfig) -> Result<(), ZWaveError> {
    service
        .request(json!({
            "op":"configure",
            "serial_port":config.serial_port,
            "cache_dir":config.cache_dir,
            "s2_access_control_key":config.s2_access_control_key,
            "s2_authenticated_key":config.s2_authenticated_key,
            "s2_unauthenticated_key":config.s2_unauthenticated_key,
            "s0_legacy_key":config.s0_legacy_key,
            "s2_lr_access_control_key":config.s2_lr_access_control_key,
            "s2_lr_authenticated_key":config.s2_lr_authenticated_key,
        }))
        .await?;
    Ok(())
}

async fn monitor(
    mut child: Child,
    reader: JoinHandle<()>,
    service: ZWaveService,
    active: ZWaveConfig,
    config: Arc<ArcSwap<Config>>,
) -> Result<DriverExit, ZWaveError> {
    loop {
        tokio::select! {
            result = child.wait() => {
                disconnect(&service, &reader, "Z-Wave driver stopped").await;
                result.map_err(|error| ZWaveError::Driver(error.to_string()))?;
                return Ok(DriverExit::Stopped);
            }
            _ = tokio::time::sleep(Duration::from_secs(2)) => {
                if config.load().zwave != active || service.generation.swap(0, std::sync::atomic::Ordering::SeqCst) > 0 {
                    let _ = child.kill().await;
                    disconnect(&service, &reader, "Z-Wave driver restarted").await;
                    return Ok(DriverExit::ConfigChanged);
                }
            }
        }
    }
}

async fn disconnect(service: &ZWaveService, reader: &JoinHandle<()>, reason: &str) {
    reader.abort();
    service.mark_all_unavailable().await;
    *service.writer.lock().await = None;
    for (_, sender) in service.pending.lock().await.drain() {
        let _ = sender.send(Err(reason.to_owned()));
    }
}

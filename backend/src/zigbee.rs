use std::{
    collections::{BTreeSet, VecDeque},
    num::NonZeroUsize,
    sync::Arc,
    time::Duration,
};

use apis_saltans_coordinator::{
    Coordinator, Device as CoordinatorDeviceEvent, Endpoints, Event as CoordinatorEvent, Joining,
    Network as CoordinatorNetworkEvent,
};
use apis_saltans_hw::{Driver, core, zdp};
use arc_swap::ArcSwap;
use chrono::Utc;
use ezsp::{Builder, Client, Startup, ezsp::network::InitBitmask};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{RwLock, broadcast, mpsc, oneshot},
    task::JoinHandle,
};
use tokio_serial::SerialPortBuilderExt;
use uuid::Uuid;

use crate::{
    config::{Config, ZigbeeConfig},
    domain::{CapabilityValue, RealtimeEvent, ZigbeeCommissioningStatus, ZigbeeControllerState},
    integrations::{DiscoveredDevice, ObservedCapability},
};

const ACTOR_CAPACITY: usize = 128;
const MIN_COMMISSIONING_SECONDS: u64 = 30;
const MAX_COMMISSIONING_SECONDS: u64 = 254;

enum Command {
    PermitJoin {
        seconds: u8,
        response: oneshot::Sender<Result<chrono::DateTime<Utc>, String>>,
    },
}

#[derive(Clone)]
pub struct ZigbeeService {
    status: Arc<RwLock<ZigbeeCommissioningStatus>>,
    commands: Arc<RwLock<Option<mpsc::Sender<Command>>>>,
    realtime: broadcast::Sender<RealtimeEvent>,
}

impl ZigbeeService {
    pub fn new(config: &ZigbeeConfig, realtime: broadcast::Sender<RealtimeEvent>) -> Self {
        Self {
            status: Arc::new(RwLock::new(status_for_config(config))),
            commands: Arc::new(RwLock::new(None)),
            realtime,
        }
    }

    pub async fn status(&self) -> ZigbeeCommissioningStatus {
        self.status.read().await.clone()
    }

    pub async fn start_commissioning(
        &self,
        duration_seconds: u64,
    ) -> Result<ZigbeeCommissioningStatus, StartCommissioningError> {
        if !(MIN_COMMISSIONING_SECONDS..=MAX_COMMISSIONING_SECONDS).contains(&duration_seconds) {
            return Err(StartCommissioningError::InvalidDuration);
        }
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or(StartCommissioningError::ControllerUnavailable)?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::PermitJoin {
                seconds: duration_seconds as u8,
                response,
            })
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?;
        let expires_at = result
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?
            .map_err(StartCommissioningError::Coordinator)?;
        self.update(|status| {
            status.state = ZigbeeControllerState::Commissioning;
            status.session_id = Some(Uuid::new_v4());
            status.permit_join_until = Some(expires_at);
            status.detail = "Pairing is open. Put one Zigbee device into pairing mode.".into();
        })
        .await;
        Ok(self.status().await)
    }

    pub async fn stop_commissioning(
        &self,
    ) -> Result<ZigbeeCommissioningStatus, StartCommissioningError> {
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or(StartCommissioningError::ControllerUnavailable)?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::PermitJoin {
                seconds: 0,
                response,
            })
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?;
        result
            .await
            .map_err(|_| StartCommissioningError::ControllerUnavailable)?
            .map_err(StartCommissioningError::Coordinator)?;
        self.mark_ready().await;
        Ok(self.status().await)
    }

    async fn set_commands(&self, commands: Option<mpsc::Sender<Command>>) {
        *self.commands.write().await = commands;
    }

    async fn update(&self, update: impl FnOnce(&mut ZigbeeCommissioningStatus)) {
        let mut status = self.status.write().await;
        update(&mut status);
        drop(status);
        let _ = self.realtime.send(RealtimeEvent::ZigbeeChanged);
    }

    async fn configure(&self, config: &ZigbeeConfig) {
        self.update(|status| {
            status.enabled = config.enabled;
            status.transport = display_transport(&config.transport);
            status.channel = config.channel;
            status.session_id = None;
            status.permit_join_until = None;
            if !config.enabled {
                status.state = ZigbeeControllerState::Disabled;
                status.detail = "Native Zigbee is disabled in haven.toml.".into();
            } else {
                status.state = ZigbeeControllerState::Connecting;
                status.detail = "Connecting directly to the Zigbee coordinator…".into();
            }
        })
        .await;
    }

    async fn mark_ready(&self) {
        self.update(|status| {
            status.state = ZigbeeControllerState::Ready;
            status.session_id = None;
            status.permit_join_until = None;
            status.detail = "Coordinator connected. Pairing is closed.".into();
        })
        .await;
    }

    async fn mark_error(&self, error: impl std::fmt::Display) {
        self.set_commands(None).await;
        self.update(|status| {
            status.state = ZigbeeControllerState::Error;
            status.session_id = None;
            status.permit_join_until = None;
            status.detail = format!("Coordinator unavailable: {error}");
        })
        .await;
    }

    async fn mark_network(&self, event: CoordinatorNetworkEvent) {
        match event {
            CoordinatorNetworkEvent::Opened => {
                self.update(|status| {
                    status.state = ZigbeeControllerState::Commissioning;
                })
                .await;
            }
            CoordinatorNetworkEvent::Closed => self.mark_ready().await,
            CoordinatorNetworkEvent::Down => {
                self.update(|status| {
                    status.state = ZigbeeControllerState::Connecting;
                    status.detail = "The Zigbee network is reconnecting…".into();
                })
                .await;
            }
            CoordinatorNetworkEvent::Up => self.mark_ready().await,
            CoordinatorNetworkEvent::Error(error) => self.mark_error(error).await,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StartCommissioningError {
    #[error("duration must be between 30 and 254 seconds")]
    InvalidDuration,
    #[error("the Zigbee coordinator is not ready")]
    ControllerUnavailable,
    #[error("the Zigbee coordinator rejected pairing: {0}")]
    Coordinator(String),
}

pub async fn supervise(
    service: ZigbeeService,
    config: Arc<ArcSwap<Config>>,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
) {
    let mut active_config: Option<ZigbeeConfig> = None;
    let mut controller: Option<JoinHandle<Result<(), String>>> = None;
    let mut tick = tokio::time::interval(Duration::from_secs(2));
    loop {
        tick.tick().await;
        let next = config.load().zigbee.clone();
        let finished = controller.as_ref().is_some_and(JoinHandle::is_finished);
        if active_config.as_ref() == Some(&next) && !finished {
            continue;
        }
        if let Some(task) = controller.take() {
            if task.is_finished() {
                match task.await {
                    Ok(Ok(())) => service.mark_error("coordinator stopped").await,
                    Ok(Err(error)) => service.mark_error(error).await,
                    Err(error) if !error.is_cancelled() => service.mark_error(error).await,
                    Err(_) => {}
                }
            } else {
                task.abort();
            }
        }
        active_config = Some(next.clone());
        service.set_commands(None).await;
        service.configure(&next).await;
        if next.enabled {
            let runtime_service = service.clone();
            let runtime_discoveries = discoveries.clone();
            controller = Some(tokio::spawn(async move {
                run_controller(runtime_service, next, runtime_discoveries).await
            }));
        }
    }
}

async fn run_controller(
    service: ZigbeeService,
    config: ZigbeeConfig,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
) -> Result<(), String> {
    if let Some(address) = config.transport.strip_prefix("tcp://") {
        let stream = tokio::net::TcpStream::connect(address)
            .await
            .map_err(|error| format!("cannot connect to {address}: {error}"))?;
        stream
            .set_nodelay(true)
            .map_err(|error| format!("cannot configure coordinator socket: {error}"))?;
        return run_ash_transport(stream, service, discoveries).await;
    }
    if let Some(path) = config.transport.strip_prefix("serial://") {
        let stream = tokio_serial::new(path, config.baud_rate)
            .open_native_async()
            .map_err(|error| format!("cannot open {path}: {error}"))?;
        return run_ash_transport(stream, service, discoveries).await;
    }
    Err("transport must start with tcp:// or serial://".into())
}

async fn run_ash_transport<T>(
    transport: T,
    service: ZigbeeService,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
) -> Result<(), String>
where
    T: AsyncRead + AsyncWrite + Send + Sync + Unpin + 'static,
{
    let (reader, writer) = tokio::io::split(transport);
    let (payload_tx, payload_rx) = mpsc::channel(ACTOR_CAPACITY);
    let (ash_handle, ash_futures) = ashv2::start(reader, writer, payload_tx);
    let mut tasks = TaskSet::default();
    tasks.spawn(ash_futures.transmitter);
    tasks.spawn(ash_futures.receiver);

    let receive = ashv2::ezsp::Receiver::new(payload_rx);
    let (client, ezsp_futures) = Client::run(ash_handle, receive, ACTOR_CAPACITY);
    tasks.spawn(ezsp_futures.transmitter);
    tasks.spawn(ezsp_futures.receiver);

    let (hardware_events, hardware_event_rx) = mpsc::channel(ACTOR_CAPACITY);
    let build = tokio::time::timeout(
        Duration::from_secs(20),
        Builder::new(client)
            .enable_route_discovery()
            .enable_address_discovery()
            .start(
                Startup::Resume(InitBitmask::NO_OPTIONS),
                coordinator_endpoints(),
                hardware_events,
            ),
    )
    .await
    .map_err(|_| "EZSP startup timed out; the radio may not contain a Zigbee network".to_owned())?
    .map_err(|error| format!("EZSP startup failed: {error}"))?;
    tasks.spawn(build.bridge);
    tasks.spawn(build.event_handler);

    let capacity = NonZeroUsize::new(ACTOR_CAPACITY).ok_or("invalid actor capacity")?;
    let (ncp, actor) = build.ncp.into_actor(capacity);
    tasks.spawn(async move {
        let _driver = actor.await;
    });
    let (events, mut event_rx) = mpsc::channel(ACTOR_CAPACITY);
    let coordinator = Coordinator::start(
        ncp,
        core::node::Descriptor::default(),
        hardware_event_rx,
        events,
    )
    .map_err(|error| format!("coordinator startup failed: {error}"))?;
    let (commands, mut command_rx) = mpsc::channel(16);
    service.set_commands(Some(commands)).await;
    service.mark_ready().await;

    loop {
        tokio::select! {
            command = command_rx.recv() => {
                let Some(Command::PermitJoin { seconds, response }) = command else {
                    return Ok(());
                };
                let requested = Duration::from_secs(u64::from(seconds));
                let result = coordinator.allow_joining(requested).await
                    .map(|actual| Utc::now() + chrono::Duration::from_std(actual).unwrap_or_default())
                    .map_err(|error| error.to_string());
                let _ = response.send(result);
            }
            event = event_rx.recv() => {
                let Some(event) = event else {
                    return Err("coordinator event stream closed".into());
                };
                handle_event(event, &coordinator, &service, &discoveries).await;
            }
        }
    }
}

async fn handle_event(
    event: CoordinatorEvent,
    coordinator: &Coordinator,
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
) {
    match event {
        CoordinatorEvent::Network(event) => service.mark_network(event).await,
        CoordinatorEvent::Device(event) => {
            let address = match event {
                CoordinatorDeviceEvent::Joined(address)
                | CoordinatorDeviceEvent::Announced(address)
                | CoordinatorDeviceEvent::Rejoined { address, .. } => Some(address),
                CoordinatorDeviceEvent::Left(_) | CoordinatorDeviceEvent::KeepAlive(_) => None,
            };
            if let Some(address) = address {
                interview_device(coordinator, address, service, discoveries).await;
            }
        }
        CoordinatorEvent::Zcl { .. } => {}
    }
}

async fn interview_device(
    coordinator: &Coordinator,
    address: core::FullAddress,
    service: &ZigbeeService,
    discoveries: &Arc<RwLock<VecDeque<DiscoveredDevice>>>,
) {
    let Ok(descriptors) = coordinator.descriptors(address.short_id()).await else {
        tracing::warn!(%address, "could not interview joined Zigbee device");
        return;
    };
    let clusters = descriptors
        .into_values()
        .filter_map(Result::ok)
        .flatten()
        .flat_map(|descriptor| descriptor.input_clusters().to_vec())
        .collect::<BTreeSet<_>>();
    let observations = clusters
        .into_iter()
        .filter_map(seed_capability_for_cluster)
        .collect::<Vec<_>>();
    let ieee = address.ieee_address().to_string();
    let short_name = ieee
        .replace(':', "")
        .chars()
        .rev()
        .take(4)
        .collect::<String>();
    let discovered = DiscoveredDevice {
        address: format!("zigbee:{ieee}"),
        name: format!(
            "Zigbee device {}",
            short_name.chars().rev().collect::<String>()
        ),
        protocol: "zigbee".into(),
        last_seen: Utc::now(),
        rssi: None,
        observations,
    };
    let discovered_count = {
        let mut devices = discoveries.write().await;
        devices.retain(|candidate| candidate.address != discovered.address);
        devices.push_front(discovered);
        devices
            .iter()
            .filter(|device| device.protocol == "zigbee")
            .count()
    };
    service
        .update(|status| {
            status.discovered_devices = discovered_count;
            status.detail = "A Zigbee device joined and is ready to be assigned to a room.".into();
        })
        .await;
}

fn seed_capability_for_cluster(cluster: u16) -> Option<ObservedCapability> {
    let (attribute, value, unit, writable) = match cluster {
        0x0001 => (0x0021, CapabilityValue::Number(0.0), Some("%"), false),
        0x0006 => (0x0000, CapabilityValue::Boolean(false), None, true),
        0x0008 => (0x0000, CapabilityValue::Number(0.0), Some("%"), true),
        0x0400 => (0x0000, CapabilityValue::Number(0.0), Some("lx"), false),
        0x0402 => (0x0000, CapabilityValue::Number(0.0), Some("°C"), false),
        0x0403 => (0x0000, CapabilityValue::Number(0.0), Some("hPa"), false),
        0x0405 => (0x0000, CapabilityValue::Number(0.0), Some("%"), false),
        0x0406 => (0x0000, CapabilityValue::Boolean(false), None, false),
        0x0500 => (0x0002, CapabilityValue::Boolean(false), None, false),
        0x0702 => (0x0000, CapabilityValue::Number(0.0), Some("kWh"), false),
        0x0B04 => (0x050B, CapabilityValue::Number(0.0), Some("W"), false),
        _ => return None,
    };
    let kind = crate::integrations::zigbee_cluster_capability(cluster, attribute)?;
    Some(ObservedCapability {
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: vec![],
    })
}

fn coordinator_endpoints() -> Box<[ezsp::Endpoint]> {
    let descriptor = zdp::SimpleDescriptor::new(
        core::Endpoint::new(1),
        core::Profile::ZigbeeHomeAutomation,
        0x0005,
        zdp::AppFlags::empty(),
        [0x0000_u16, 0x0003, 0x0019].into_iter().collect(),
        [
            0x0000_u16, 0x0001, 0x0003, 0x0006, 0x0008, 0x0019, 0x0400, 0x0402, 0x0403, 0x0405,
            0x0406, 0x0500, 0x0702, 0x0B04,
        ]
        .into_iter()
        .collect(),
    );
    vec![descriptor.into()].into_boxed_slice()
}

fn status_for_config(config: &ZigbeeConfig) -> ZigbeeCommissioningStatus {
    ZigbeeCommissioningStatus {
        enabled: config.enabled,
        state: if config.enabled {
            ZigbeeControllerState::Connecting
        } else {
            ZigbeeControllerState::Disabled
        },
        transport: display_transport(&config.transport),
        channel: config.channel,
        session_id: None,
        permit_join_until: None,
        discovered_devices: 0,
        detail: if config.enabled {
            "Connecting directly to the Zigbee coordinator…".into()
        } else {
            "Native Zigbee is disabled in haven.toml.".into()
        },
    }
}

fn display_transport(transport: &str) -> String {
    transport.to_owned()
}

#[derive(Default)]
struct TaskSet(Vec<JoinHandle<()>>);

impl TaskSet {
    fn spawn(&mut self, future: impl Future<Output = ()> + Send + 'static) {
        self.0.push(tokio::spawn(future));
    }
}

impl Drop for TaskSet {
    fn drop(&mut self) {
        for task in &self.0 {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_joined_clusters_to_typed_capabilities() {
        assert_eq!(
            seed_capability_for_cluster(0x0402).map(|capability| capability.kind),
            Some(crate::domain::CapabilityKind::Temperature)
        );
        assert_eq!(
            seed_capability_for_cluster(0x0006).map(|capability| capability.kind),
            Some(crate::domain::CapabilityKind::Switch)
        );
        assert!(seed_capability_for_cluster(0xFFFF).is_none());
    }

    #[tokio::test]
    async fn rejects_commissioning_without_a_ready_controller() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert!(matches!(
            service.start_commissioning(120).await,
            Err(StartCommissioningError::ControllerUnavailable)
        ));
    }

    #[tokio::test]
    async fn validates_commissioning_window_before_contacting_radio() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        assert!(matches!(
            service.start_commissioning(255).await,
            Err(StartCommissioningError::InvalidDuration)
        ));
    }

    #[tokio::test]
    async fn commissioning_uses_the_coordinator_command_boundary() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        let (commands, mut receiver) = mpsc::channel(1);
        service.set_commands(Some(commands)).await;
        tokio::spawn(async move {
            let Some(Command::PermitJoin { seconds, response }) = receiver.recv().await else {
                return;
            };
            assert_eq!(seconds, 120);
            let _ = response.send(Ok(Utc::now() + chrono::Duration::seconds(120)));
        });

        let status = service
            .start_commissioning(120)
            .await
            .expect("pairing opens");
        assert_eq!(status.state, ZigbeeControllerState::Commissioning);
        assert!(status.session_id.is_some());
        assert!(status.permit_join_until.is_some());
    }
}

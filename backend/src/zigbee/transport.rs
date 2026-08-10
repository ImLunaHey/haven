use std::{collections::VecDeque, future::Future, num::NonZeroUsize, sync::Arc, time::Duration};

use apis_saltans_coordinator::{Coordinator, Joining};
use apis_saltans_hw::{Driver, core, zdp};
use chrono::Utc;
use ezsp::{
    Builder, Client, InitializationParameters, Startup,
    ember::{join::Method, security::initial::Bitmask},
    ezsp::network::InitBitmask,
};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{RwLock, mpsc},
    task::JoinHandle,
};
use tokio_serial::SerialPortBuilderExt;

use super::{
    Command, NetworkStartup, ObservationBatch, ZigbeeService, execute_device_command, handle_event,
    network_credentials, start_ota_update,
};
use crate::{config::ZigbeeConfig, integrations::DiscoveredDevice};

const ACTOR_CAPACITY: usize = 128;
const ZIGBEE_ALLIANCE_LINK_KEY: [u8; 16] = *b"ZigBeeAlliance09";

pub(super) async fn run(
    service: ZigbeeService,
    config: ZigbeeConfig,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: mpsc::UnboundedSender<ObservationBatch>,
    network_startup: Option<NetworkStartup>,
) -> Result<(), String> {
    if let Some(address) = config.transport.strip_prefix("tcp://") {
        let stream = tokio::net::TcpStream::connect(address)
            .await
            .map_err(|error| format!("cannot connect to {address}: {error}"))?;
        stream
            .set_nodelay(true)
            .map_err(|error| format!("cannot configure coordinator socket: {error}"))?;
        return run_ash(stream, service, discoveries, observations, network_startup).await;
    }
    if let Some(path) = config.transport.strip_prefix("serial://") {
        let stream = tokio_serial::new(path, config.baud_rate)
            .open_native_async()
            .map_err(|error| format!("cannot open {path}: {error}"))?;
        return run_ash(stream, service, discoveries, observations, network_startup).await;
    }
    Err("transport must start with tcp:// or serial://".into())
}

async fn run_ash<T>(
    transport: T,
    service: ZigbeeService,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: mpsc::UnboundedSender<ObservationBatch>,
    network_startup: Option<NetworkStartup>,
) -> Result<(), String>
where
    T: AsyncRead + AsyncWrite + Send + Sync + Unpin + 'static,
{
    let (coordinator, mut event_rx, tasks) = start_coordinator(transport, network_startup).await?;
    let result = event_loop(
        coordinator,
        service,
        discoveries,
        observations,
        &mut event_rx,
    )
    .await;
    drop(tasks);
    result
}

async fn start_coordinator<T>(
    transport: T,
    network_startup: Option<NetworkStartup>,
) -> Result<
    (
        Coordinator,
        mpsc::Receiver<apis_saltans_coordinator::Event>,
        TaskSet,
    ),
    String,
>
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
                startup_mode(network_startup)?,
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
    let (events, event_rx) = mpsc::channel(ACTOR_CAPACITY);
    let coordinator = Coordinator::start(
        ncp,
        core::node::Descriptor::default(),
        hardware_event_rx,
        events,
    )
    .map_err(|error| format!("coordinator startup failed: {error}"))?;
    Ok((coordinator, event_rx, tasks))
}

fn startup_mode(network_startup: Option<NetworkStartup>) -> Result<Startup, String> {
    let Some(network_startup) = network_startup else {
        return Ok(Startup::Resume(InitBitmask::NO_OPTIONS));
    };
    let backup = match network_startup {
        NetworkStartup::Create(backup) | NetworkStartup::Restore(backup) => backup,
    };
    Ok(Startup::Initialize(InitializationParameters::new(
        network_credentials(&backup)?,
        ZIGBEE_ALLIANCE_LINK_KEY,
        backup.channel,
        Method::MacAssociation,
        Bitmask::STANDARD_SECURITY_MODE,
    )))
}

async fn event_loop(
    coordinator: Coordinator,
    service: ZigbeeService,
    discoveries: Arc<RwLock<VecDeque<DiscoveredDevice>>>,
    observations: mpsc::UnboundedSender<ObservationBatch>,
    event_rx: &mut mpsc::Receiver<apis_saltans_coordinator::Event>,
) -> Result<(), String> {
    let (commands, mut command_rx) = mpsc::channel(16);
    service.set_commands(Some(commands)).await;
    service.mark_ready().await;
    loop {
        tokio::select! {
            command = command_rx.recv() => {
                let Some(command) = command else { return Ok(()); };
                handle_command(command, &coordinator, &service).await;
            }
            event = event_rx.recv() => {
                let Some(event) = event else {
                    return Err("coordinator event stream closed".into());
                };
                handle_event(event, &coordinator, &service, &discoveries, &observations).await;
            }
        }
    }
}

async fn handle_command(command: Command, coordinator: &Coordinator, service: &ZigbeeService) {
    match command {
        Command::PermitJoin { seconds, response } => {
            let requested = Duration::from_secs(u64::from(seconds));
            let result = coordinator
                .allow_joining(requested)
                .await
                .map(|actual| Utc::now() + chrono::Duration::from_std(actual).unwrap_or_default())
                .map_err(|error| error.to_string());
            let _ = response.send(result);
        }
        Command::SetCapability {
            address,
            kind,
            value,
            response,
        } => {
            let result = execute_device_command(coordinator, service, &address, kind, value).await;
            service.record_command(&result).await;
            let _ = response.send(result);
        }
        Command::StartOta {
            address,
            image,
            image_path,
            status,
            response,
        } => {
            let result = start_ota_update(
                coordinator.clone(),
                service.clone(),
                address,
                *image,
                image_path,
                status,
            )
            .await;
            let _ = response.send(result);
        }
    }
}

fn coordinator_endpoints() -> Box<[ezsp::Endpoint]> {
    let descriptor = zdp::SimpleDescriptor::new(
        core::Endpoint::new(1),
        core::Profile::ZigbeeHomeAutomation,
        0x0005,
        zdp::AppFlags::empty(),
        [0x0000_u16, 0x0003, 0x0019].into_iter().collect(),
        [
            0x0000_u16, 0x0001, 0x0003, 0x0006, 0x0008, 0x0019, 0x0300, 0x0400, 0x0402, 0x0403,
            0x0405, 0x0406, 0x0500, 0x0702, 0x0B04,
        ]
        .into_iter()
        .collect(),
    );
    vec![descriptor.into()].into_boxed_slice()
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
    use tokio::sync::broadcast;

    use super::*;

    #[tokio::test]
    async fn rejects_unknown_transport_schemes() {
        let (realtime, _) = broadcast::channel(1);
        let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
        let config = ZigbeeConfig {
            enabled: true,
            transport: "usb://coordinator".into(),
            ..ZigbeeConfig::default()
        };
        let discoveries = Arc::new(RwLock::new(VecDeque::new()));
        let (observations, _) = mpsc::unbounded_channel();
        assert_eq!(
            run(service, config, discoveries, observations, None).await,
            Err("transport must start with tcp:// or serial://".into())
        );
    }
}

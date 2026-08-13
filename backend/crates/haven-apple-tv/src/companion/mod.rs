mod connection;
mod crypto;

use crate::{App, CredentialStore, Device, Error, Protocol, Result, Snapshot};
use apple_opack::{Value, opack_dict};
use connection::Connection;
use hap_crypto::{ControllerKeypair, PairSetupClient, PairSetupStep};
use hap_tlv8::Tlv8Writer;
use std::time::Duration;

const FRAME_PAIR_SETUP_START: u8 = 3;
const FRAME_PAIR_SETUP_NEXT: u8 = 4;
const FRAME_ENCRYPTED_OPACK: u8 = 8;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Play,
    Pause,
    Next,
    Previous,
    Home,
    HomeHold,
    Menu,
    TopMenu,
    Up,
    Down,
    Left,
    Right,
    Select,
    PlayPause,
    SkipForward,
    SkipBackward,
    VolumeUp,
    VolumeDown,
    PowerOn,
    PowerOff,
    SetVolume(f64),
    LaunchApp(String),
}

pub struct Client {
    connection: Connection,
    xid: u64,
}

impl Client {
    pub async fn connect(device: &Device, store: &CredentialStore) -> Result<Self> {
        let service = device
            .service(Protocol::Companion)
            .ok_or_else(|| Error::Protocol("device does not advertise Companion control".into()))?;
        let credentials = store.companion_credentials(device)?;
        let mut connection = Connection::connect(device.address, service.port).await?;
        crypto::pair_verify(&mut connection, &credentials).await?;
        let mut client = Self {
            connection,
            xid: random_u32() as u64,
        };
        client.initialize(&credentials.controller_id).await?;
        Ok(client)
    }

    pub async fn snapshot(&mut self) -> Result<Snapshot> {
        let apps = self.apps().await.unwrap_or_default();
        let power = self
            .request("FetchAttentionState", Value::Dict(Vec::new()))
            .await
            .ok()
            .and_then(|response| {
                response
                    .get("_c")
                    .and_then(|content| content.get("state"))
                    .and_then(Value::as_u64)
            })
            .map(|state| if state == 1 { "off" } else { "on" }.to_owned());
        let volume = self
            .media_control(5, None)
            .await
            .ok()
            .and_then(|response| {
                response
                    .get("_c")
                    .and_then(|content| content.get("_vol"))
                    .and_then(Value::as_f64)
            })
            .map(|value| value * 100.0);
        Ok(Snapshot {
            power,
            volume,
            apps,
        })
    }

    pub async fn execute(&mut self, command: Command) -> Result<()> {
        match command {
            Command::Play => {
                self.media_control(1, None).await?;
            }
            Command::Pause => {
                self.media_control(2, None).await?;
            }
            Command::Next => {
                self.media_control(3, None).await?;
            }
            Command::Previous => {
                self.media_control(4, None).await?;
            }
            Command::SkipForward => {
                self.media_control(7, Some(("_skpS", 10.0))).await?;
            }
            Command::SkipBackward => {
                self.media_control(7, Some(("_skpS", -10.0))).await?;
            }
            Command::SetVolume(level) => {
                if !level.is_finite() || !(0.0..=100.0).contains(&level) {
                    return Err(Error::Protocol("volume must be between 0 and 100".into()));
                }
                self.media_control(6, Some(("_vol", level / 100.0))).await?;
            }
            Command::LaunchApp(requested) => {
                let apps = self.apps().await?;
                let identifier = apps
                    .iter()
                    .find(|app| {
                        app.identifier == requested || app.name.eq_ignore_ascii_case(&requested)
                    })
                    .map(|app| app.identifier.clone())
                    .ok_or_else(|| Error::Protocol("unknown Apple TV application".into()))?;
                self.request("_launchApp", opack_dict! { "_bundleID" => identifier })
                    .await?;
            }
            Command::HomeHold => {
                self.hid(true, 7).await?;
                tokio::time::sleep(Duration::from_secs(1)).await;
                self.hid(false, 7).await?;
            }
            other => {
                let (down, code) = match other {
                    Command::Home => (true, 7),
                    Command::Menu | Command::TopMenu => (true, 5),
                    Command::Up => (true, 1),
                    Command::Down => (true, 2),
                    Command::Left => (true, 3),
                    Command::Right => (true, 4),
                    Command::Select => (true, 6),
                    Command::PlayPause => (true, 14),
                    Command::VolumeUp => (true, 8),
                    Command::VolumeDown => (true, 9),
                    Command::PowerOn => (false, 13),
                    Command::PowerOff => (false, 12),
                    _ => unreachable!("commands handled above"),
                };
                if down {
                    self.hid(true, code).await?;
                }
                self.hid(false, code).await?;
            }
        }
        Ok(())
    }

    async fn initialize(&mut self, controller_id: &[u8]) -> Result<()> {
        let public_id = String::from_utf8_lossy(controller_id).into_owned();
        self.request(
            "_systemInfo",
            opack_dict! {
                "_bf" => 0u64,
                "_cf" => 512u64,
                "_clFl" => 128u64,
                "_i" => public_id.clone(),
                "_idsID" => controller_id.to_vec(),
                "_pubID" => public_id,
                "_sf" => 256u64,
                "_sv" => "170.18",
                "model" => "Haven",
                "name" => "Haven (Remote)",
            },
        )
        .await?;
        self.request(
            "_touchStart",
            opack_dict! { "_height" => 1000u64, "_tFl" => 0u64, "_width" => 1000u64 },
        )
        .await?;
        let local_sid = random_u32() as u64;
        self.request(
            "_sessionStart",
            opack_dict! { "_srvT" => "com.apple.tvremoteservices", "_sid" => local_sid },
        )
        .await?;
        let _ = self
            .request(
                "TVRCSessionStart",
                opack_dict! { "ProtocolVersionKey" => "1.2" },
            )
            .await;
        Ok(())
    }

    async fn apps(&mut self) -> Result<Vec<App>> {
        let response = self
            .request("FetchLaunchableApplicationsEvent", Value::Dict(Vec::new()))
            .await?;
        let content = response
            .get("_c")
            .ok_or_else(|| Error::Protocol("application list has no content".into()))?;
        let Value::Dict(entries) = content else {
            return Err(Error::Protocol(
                "application list has invalid content".into(),
            ));
        };
        let mut apps = entries
            .iter()
            .filter_map(|(identifier, name)| {
                Some(App {
                    identifier: identifier.as_str()?.to_owned(),
                    name: name.as_str()?.to_owned(),
                })
            })
            .collect::<Vec<_>>();
        apps.sort_by(|left, right| {
            left.name
                .to_ascii_lowercase()
                .cmp(&right.name.to_ascii_lowercase())
        });
        Ok(apps)
    }

    async fn hid(&mut self, down: bool, code: u64) -> Result<Value> {
        self.request(
            "_hidC",
            opack_dict! { "_hBtS" => if down { 1u64 } else { 2u64 }, "_hidC" => code },
        )
        .await
    }

    async fn media_control(&mut self, code: u64, value: Option<(&str, f64)>) -> Result<Value> {
        let mut content = vec![(Value::from("_mcc"), Value::from(code))];
        if let Some((key, value)) = value {
            content.push((Value::from(key), Value::from(value)));
        }
        self.request("_mcc", Value::Dict(content)).await
    }

    async fn request(&mut self, identifier: &str, content: Value) -> Result<Value> {
        let xid = self.xid;
        self.xid = self.xid.wrapping_add(1);
        let message =
            opack_dict! { "_i" => identifier, "_t" => 2u64, "_c" => content, "_x" => xid };
        self.connection
            .write_opack(FRAME_ENCRYPTED_OPACK, &message)
            .await?;
        loop {
            let (frame, response) =
                tokio::time::timeout(Duration::from_secs(8), self.connection.read_opack())
                    .await
                    .map_err(|_| Error::Protocol(format!("{identifier} timed out")))??;
            if frame != FRAME_ENCRYPTED_OPACK {
                continue;
            }
            if response.get("_t").and_then(Value::as_u64) == Some(3)
                && response.get("_x").and_then(Value::as_u64) == Some(xid)
            {
                if let Some(message) = response.get("_em").and_then(Value::as_str) {
                    return Err(Error::Protocol(format!("{identifier} failed: {message}")));
                }
                return Ok(response);
            }
        }
    }
}

pub struct PairingSession {
    connection: Connection,
    device: Device,
    first_response: Vec<u8>,
}

impl PairingSession {
    pub async fn begin(device: Device) -> Result<Self> {
        let service = device
            .service(Protocol::Companion)
            .ok_or_else(|| Error::Pairing("device does not advertise Companion pairing".into()))?;
        let mut connection = Connection::connect(device.address, service.port).await?;
        let mut m1 = Vec::new();
        let mut writer = Tlv8Writer::new(&mut m1);
        writer.push_u8(0, 0);
        writer.push_u8(6, 1);
        let response = connection
            .auth_exchange(
                FRAME_PAIR_SETUP_START,
                FRAME_PAIR_SETUP_NEXT,
                opack_dict! {
                    "_pd" => m1,
                    "_pwTy" => 1u64,
                },
            )
            .await?;
        let first_response = pairing_data(&response)?.to_vec();
        Ok(Self {
            connection,
            device,
            first_response,
        })
    }

    pub(crate) async fn finish(mut self, pin: &str) -> Result<CompletedPairing> {
        if pin.is_empty() || pin.len() > 8 || !pin.bytes().all(|value| value.is_ascii_digit()) {
            return Err(Error::Pairing(
                "pairing PIN must contain only digits".into(),
            ));
        }
        let controller_id = uuid::Uuid::new_v4().to_string();
        let controller = ControllerKeypair::generate(controller_id.clone());
        let mut setup = PairSetupClient::new(pin, controller.clone())
            .map_err(|error| Error::Pairing(error.to_string()))?;
        let _ = setup.start();
        let m3 = expect_send(setup.handle(&self.first_response))?;
        let response = self
            .connection
            .auth_exchange(
                FRAME_PAIR_SETUP_NEXT,
                FRAME_PAIR_SETUP_NEXT,
                opack_dict! { "_pd" => m3, "_pwTy" => 1u64 },
            )
            .await?;
        let m5 = expect_send(setup.handle(pairing_data(&response)?))?;
        let response = self
            .connection
            .auth_exchange(
                FRAME_PAIR_SETUP_NEXT,
                FRAME_PAIR_SETUP_NEXT,
                opack_dict! { "_pd" => m5, "_pwTy" => 1u64 },
            )
            .await?;
        let pairing = match setup
            .handle(pairing_data(&response)?)
            .map_err(|error| Error::Pairing(error.to_string()))?
        {
            PairSetupStep::Done(pairing) => pairing,
            PairSetupStep::Send(_) => return Err(Error::Pairing("pairing did not finish".into())),
        };
        let raw = format!(
            "{}:{}:{}:{}",
            hex::encode(pairing.ltpk),
            hex::encode(controller.seed()),
            hex::encode(pairing.pairing_id.as_bytes()),
            hex::encode(controller_id.as_bytes())
        );
        Ok(CompletedPairing {
            device: self.device,
            identifier: pairing.pairing_id,
            credentials: raw,
        })
    }
}

pub(crate) struct CompletedPairing {
    pub(crate) device: Device,
    pub(crate) identifier: String,
    pub(crate) credentials: String,
}

fn expect_send(
    step: std::result::Result<PairSetupStep, hap_crypto::CryptoError>,
) -> Result<Vec<u8>> {
    match step.map_err(|error| Error::Pairing(error.to_string()))? {
        PairSetupStep::Send(message) => Ok(message),
        PairSetupStep::Done(_) => Err(Error::Pairing("pairing finished too early".into())),
    }
}

fn pairing_data(value: &Value) -> Result<&[u8]> {
    value
        .get("_pd")
        .and_then(Value::as_bytes)
        .ok_or_else(|| Error::Pairing("pairing response has no credential data".into()))
}

fn random_u32() -> u32 {
    rand::random()
}

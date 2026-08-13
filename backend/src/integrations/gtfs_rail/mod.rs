mod assemble;

use std::{io::Cursor, time::Duration};

use anyhow::{Context, Result, bail, ensure};
use gtfs_realtime::FeedMessage;
use gtfs_structures::{Gtfs, GtfsReader};
use prost::Message;

pub use assemble::{StaticNetwork, assemble, parse_static};

const MAX_STATIC_BYTES: usize = 16 * 1_048_576;
const MAX_REALTIME_BYTES: usize = 2 * 1_048_576;

#[derive(Debug, Clone, Copy)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub attribution_url: &'static str,
    pub static_url: &'static str,
    pub realtime_url: &'static str,
    pub fallback_color: &'static str,
}

pub const EUROSTAR: Provider = Provider {
    id: "eurostar",
    name: "Eurostar",
    attribution_url: "https://transport.data.gouv.fr/datasets/eurostar-gtfs-plan-de-transport-et-temps-reel",
    static_url: "https://integration-storage.dm.eurostar.com/gtfs-prod/gtfs_static_commercial_v2.zip",
    realtime_url: "https://integration-storage.dm.eurostar.com/gtfs-prod/gtfs_rt_v2.bin",
    fallback_color: "#F2C300",
};

pub const SNCF: Provider = Provider {
    id: "sncf",
    name: "SNCF",
    attribution_url: "https://transport.data.gouv.fr/datasets/horaires-sncf",
    static_url: "https://eu.ftp.opendatasoft.com/sncf/plandata/Export_OpenData_SNCF_GTFS_NewTripId.zip",
    realtime_url: "https://proxy.transport.data.gouv.fr/resource/sncf-gtfs-rt-trip-updates",
    fallback_color: "#8A2BE2",
};

pub async fn fetch_static(client: &reqwest::Client, provider: Provider) -> Result<StaticNetwork> {
    let bytes = get_bounded(client, provider.static_url, MAX_STATIC_BYTES).await?;
    tokio::task::spawn_blocking(move || {
        let raw = GtfsReader::default()
            .raw()
            .read_from_reader(Cursor::new(bytes))
            .context("could not read GTFS schedule")?;
        let gtfs = Gtfs::try_from(raw).context("could not link GTFS schedule")?;
        parse_static(gtfs, provider)
    })
    .await
    .context("GTFS schedule parser stopped unexpectedly")?
}

pub async fn fetch_realtime(client: &reqwest::Client, provider: Provider) -> Result<FeedMessage> {
    let bytes = get_bounded(client, provider.realtime_url, MAX_REALTIME_BYTES).await?;
    FeedMessage::decode(bytes).context("invalid GTFS-Realtime feed")
}

async fn get_bounded(client: &reqwest::Client, url: &str, maximum: usize) -> Result<bytes::Bytes> {
    let response = client
        .get(url)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .context("rail feed request failed")?
        .error_for_status()
        .context("rail feed returned an error response")?;
    if response
        .content_length()
        .is_some_and(|length| length > maximum as u64)
    {
        bail!("rail feed response exceeded {maximum} bytes");
    }
    let bytes = response.bytes().await.context("could not read rail feed")?;
    ensure!(
        bytes.len() <= maximum,
        "rail feed response exceeded {maximum} bytes"
    );
    Ok(bytes)
}

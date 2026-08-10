use anyhow::{Context, Result, bail};
use reqwest::Url;

use crate::config::{ServiceKind, ServiceTargetConfig};

pub(super) fn path(kind: ServiceKind) -> &'static str {
    use ServiceKind::*;
    match kind {
        Sonarr | Radarr | Lidarr => "api/v3/system/status",
        Sabnzbd => "api",
        Tautulli => "api/v2",
        Octoprint => "api/version",
        Immich => "api/server/version",
        Nextcloud => "status.php",
        Proxmoxve => "api2/json/version",
        Portainer => "api/status",
        Glances => "api/4/all",
        PiHole => "admin/api.php",
        Adguard => "control/stats",
        Github | GitlabCi => "",
        UptimeKuma => "metrics",
        Emby => "emby/System/Info/Public",
        Seerr => "api/v1/status",
        Ombi => "api/v1/Status",
        PaperlessNgx => "api/statistics/",
        Volumio => "api/v1/getSystemVersion",
        Owntone => "api/config",
        Plex => "identity",
        UptimeRobot => "v2/getAccountDetails",
        Prometheus => "api/v1/status/buildinfo",
        Influxdb => "health",
        Sentry => "api/0/",
        Cloudflare => "client/v4/user/tokens/verify",
        Tailscale => "api/v2/tailnet/-/devices",
        Opnsense => "api/core/system/status",
        Syncthing => "rest/system/status",
        Qbittorrent => "api/v2/app/version",
        MetNo
        | Openweathermap
        | Accuweather
        | Tomorrowio
        | Weatherflow
        | Nws
        | Buienradar
        | MeteoFrance
        | Aemet
        | Smhi
        | Ipma
        | Waqi
        | Airnow
        | Openuv
        | ForecastSolar
        | Bitcoin
        | Coinbase
        | Openexchangerates
        | AlphaVantage
        | Etherscan
        | Kraken
        | SteamOnline
        | Lastfm
        | Twitch
        | Youtube
        | Discogs
        | Reddit
        | Lichess
        | ChessCom
        | Iss
        | Opensky
        | UsgsEarthquakesFeed
        | Gdacs
        | Homewizard
        | Ecowitt
        | Airgradient
        | Airthings
        | Purpleair
        | AmbientStation
        | Luftdaten
        | AirvisualPro
        | Awair
        | Airly
        | Co2signal
        | Tibber
        | Sense
        | Smappee
        | Flume
        | Dropbox
        | Onedrive
        | OnedriveForBusiness
        | GoogleDrive
        | GoogleSheets
        | GoogleTasks
        | Todoist
        | Mealie
        | Tractive
        | Notion
        | GoogleMail
        | Fitbit
        | Withings
        | Dexcom
        | Monzo
        | Starlingbank
        | Nextdns
        | Duckdns
        | WazeTravelTime
        | GoogleTravelTime
        | HereTravelTime
        | SwissPublicTransport
        | NederlandseSpoorwegen
        | EnturPublicTransport
        | TransportNsw
        | UkTransport
        | LondonUnderground
        | Mta
        | Rejseplanen
        | Vasttrafik
        | Rmvtransport
        | Delijn
        | Nmbs
        | IrishRailTransport
        | Citybikes
        | EnphaseEnvoy
        | Fronius
        | Solaredge
        | Sma
        | GrowattServer
        | Powerwall
        | TeslaWallConnector
        | Wallbox
        | VictronGx
        | Homevolt
        | Solax
        | KostalPlenticore
        | Apsystems
        | Pvoutput
        | Iotawatt
        | Emoncms
        | Youless => "",
    }
}

pub(super) fn endpoint(target: &ServiceTargetConfig, suffix: &str) -> Result<Url> {
    let mut url = Url::parse(target.base_url.trim()).context("invalid service URL")?;
    if suffix.is_empty() {
        return Ok(url);
    }
    let mut path = url
        .path_segments_mut()
        .map_err(|()| anyhow::anyhow!("service URL cannot be a base URL"))?;
    path.pop_if_empty();
    for segment in suffix.split('/') {
        path.push(segment);
    }
    drop(path);
    Ok(url)
}

pub(super) fn required_token(target: &ServiceTargetConfig) -> Result<&str> {
    if target.token.trim().is_empty() {
        bail!("missing API token");
    }
    Ok(target.token.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> ServiceTargetConfig {
        ServiceTargetConfig {
            base_url: "https://service.example.test/root".into(),
            token: " token ".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn appends_service_paths_without_losing_the_base_path() {
        let url = endpoint(&target(), "api/v3/status").unwrap();
        assert_eq!(
            url.as_str(),
            "https://service.example.test/root/api/v3/status"
        );
    }

    #[test]
    fn rejects_missing_tokens_and_trims_present_tokens() {
        assert_eq!(required_token(&target()).unwrap(), "token");
        let missing = ServiceTargetConfig::default();
        assert!(required_token(&missing).is_err());
    }
}

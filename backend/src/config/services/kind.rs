use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ServiceKind {
    Sonarr,
    Radarr,
    Lidarr,
    Sabnzbd,
    Tautulli,
    Octoprint,
    Immich,
    Nextcloud,
    Proxmoxve,
    Portainer,
    Glances,
    PiHole,
    Adguard,
    Github,
    GitlabCi,
    UptimeKuma,
    Emby,
    Seerr,
    Ombi,
    PaperlessNgx,
    Volumio,
    Owntone,
    Plex,
    UptimeRobot,
    Prometheus,
    Influxdb,
    Sentry,
    Cloudflare,
    Tailscale,
    Opnsense,
    Syncthing,
    Qbittorrent,
    MetNo,
    Openweathermap,
    Accuweather,
    Tomorrowio,
    Weatherflow,
    Nws,
    Buienradar,
    MeteoFrance,
    Aemet,
    Smhi,
    Ipma,
    Waqi,
    Airnow,
    Openuv,
    ForecastSolar,
    Bitcoin,
    Coinbase,
    Openexchangerates,
    AlphaVantage,
    Etherscan,
    Kraken,
    SteamOnline,
    Lastfm,
    Twitch,
    Youtube,
    Discogs,
    Reddit,
    Lichess,
    ChessCom,
    Iss,
    Opensky,
    UsgsEarthquakesFeed,
    Gdacs,
    Homewizard,
    Ecowitt,
    Airgradient,
    Airthings,
    Purpleair,
    AmbientStation,
    Luftdaten,
    AirvisualPro,
    Awair,
    Airly,
    Co2signal,
    Tibber,
    Sense,
    Smappee,
    Flume,
    Dropbox,
    Onedrive,
    OnedriveForBusiness,
    GoogleDrive,
    GoogleSheets,
    GoogleTasks,
    Todoist,
    Mealie,
    Tractive,
    Notion,
    GoogleMail,
    Fitbit,
    Withings,
    Dexcom,
    Monzo,
    Starlingbank,
    Nextdns,
    Duckdns,
    WazeTravelTime,
    GoogleTravelTime,
    HereTravelTime,
    SwissPublicTransport,
    NederlandseSpoorwegen,
    EnturPublicTransport,
    TransportNsw,
    UkTransport,
    LondonUnderground,
    Mta,
    Rejseplanen,
    Vasttrafik,
    Rmvtransport,
    Delijn,
    Nmbs,
    IrishRailTransport,
    Citybikes,
    EnphaseEnvoy,
    Fronius,
    Solaredge,
    Sma,
    GrowattServer,
    Powerwall,
    TeslaWallConnector,
    Wallbox,
    VictronGx,
    Homevolt,
    Solax,
    KostalPlenticore,
    Apsystems,
    Pvoutput,
    Iotawatt,
    Emoncms,
    Youless,
}

impl ServiceKind {
    pub(super) fn credentials_valid(self, token: &str, username: &str, password: &str) -> bool {
        let has_token = !token.trim().is_empty();
        let has_credentials = !username.trim().is_empty() && !password.trim().is_empty();
        if self.requires_token() {
            return has_token;
        }
        if self.is_public() {
            return true;
        }
        match self {
            Self::Pvoutput => has_token && !username.trim().is_empty(),
            Self::Adguard | Self::Opnsense | Self::Qbittorrent => has_credentials,
            Self::Twitch => has_token && !username.trim().is_empty(),
            Self::Ecowitt | Self::AmbientStation => has_token && !password.trim().is_empty(),
            Self::Flume => has_token && !username.trim().is_empty(),
            _ => false,
        }
    }

    fn requires_token(self) -> bool {
        self.requires_token_for_service() || self.requires_token_for_cloud()
    }

    fn requires_token_for_service(self) -> bool {
        matches!(
            self,
            Self::Sonarr
                | Self::Radarr
                | Self::Lidarr
                | Self::Sabnzbd
                | Self::Tautulli
                | Self::Octoprint
                | Self::Immich
                | Self::Proxmoxve
                | Self::Seerr
                | Self::Ombi
                | Self::PaperlessNgx
                | Self::Plex
                | Self::UptimeRobot
                | Self::Sentry
                | Self::Cloudflare
                | Self::Tailscale
                | Self::Syncthing
                | Self::Openweathermap
                | Self::Accuweather
                | Self::Tomorrowio
                | Self::Weatherflow
                | Self::MeteoFrance
                | Self::Aemet
                | Self::Waqi
                | Self::Airnow
                | Self::Openuv
                | Self::Openexchangerates
                | Self::AlphaVantage
                | Self::Etherscan
                | Self::SteamOnline
                | Self::Lastfm
                | Self::Youtube
                | Self::Discogs
                | Self::Reddit
                | Self::Airthings
                | Self::Purpleair
                | Self::Awair
                | Self::Airly
                | Self::Co2signal
                | Self::Tibber
                | Self::Sense
                | Self::Smappee
        )
    }

    fn requires_token_for_cloud(self) -> bool {
        matches!(
            self,
            Self::Dropbox
                | Self::Onedrive
                | Self::OnedriveForBusiness
                | Self::GoogleDrive
                | Self::GoogleSheets
                | Self::GoogleTasks
                | Self::Todoist
                | Self::Mealie
                | Self::Tractive
                | Self::Notion
                | Self::GoogleMail
                | Self::Fitbit
                | Self::Withings
                | Self::Dexcom
                | Self::Monzo
                | Self::Starlingbank
                | Self::Nextdns
                | Self::Duckdns
                | Self::GoogleTravelTime
                | Self::HereTravelTime
                | Self::NederlandseSpoorwegen
                | Self::TransportNsw
                | Self::UkTransport
                | Self::Mta
                | Self::Rejseplanen
                | Self::Vasttrafik
                | Self::Rmvtransport
                | Self::Delijn
                | Self::EnphaseEnvoy
                | Self::Solaredge
                | Self::GrowattServer
                | Self::Powerwall
                | Self::Wallbox
                | Self::VictronGx
                | Self::Homevolt
                | Self::Solax
                | Self::KostalPlenticore
                | Self::Apsystems
                | Self::Emoncms
        )
    }

    fn is_public(self) -> bool {
        matches!(
            self,
            Self::Nextcloud
                | Self::Portainer
                | Self::Glances
                | Self::PiHole
                | Self::Github
                | Self::GitlabCi
                | Self::UptimeKuma
                | Self::Emby
                | Self::Volumio
                | Self::Owntone
                | Self::Prometheus
                | Self::Influxdb
                | Self::MetNo
                | Self::Nws
                | Self::Buienradar
                | Self::Smhi
                | Self::Ipma
                | Self::ForecastSolar
                | Self::Bitcoin
                | Self::Coinbase
                | Self::Kraken
                | Self::Lichess
                | Self::ChessCom
                | Self::Iss
                | Self::Opensky
                | Self::UsgsEarthquakesFeed
                | Self::Gdacs
                | Self::Homewizard
                | Self::Airgradient
                | Self::Luftdaten
                | Self::AirvisualPro
                | Self::WazeTravelTime
                | Self::SwissPublicTransport
                | Self::EnturPublicTransport
                | Self::LondonUnderground
                | Self::Nmbs
                | Self::IrishRailTransport
                | Self::Citybikes
                | Self::Fronius
                | Self::Sma
                | Self::TeslaWallConnector
                | Self::Iotawatt
                | Self::Youless
        )
    }
}

#[cfg(test)]
mod tests {
    use super::ServiceKind;

    #[test]
    fn credential_rules_distinguish_token_basic_and_public_services() {
        assert!(ServiceKind::Sonarr.credentials_valid("token", "", ""));
        assert!(!ServiceKind::Sonarr.credentials_valid("", "", ""));
        assert!(ServiceKind::Adguard.credentials_valid("", "user", "password"));
        assert!(!ServiceKind::Adguard.credentials_valid("token", "", ""));
        assert!(ServiceKind::MetNo.credentials_valid("", "", ""));
    }
}

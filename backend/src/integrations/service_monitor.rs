use anyhow::{Context, Result, bail};
use reqwest::{Client, RequestBuilder, Url};
use serde_json::Value;

use crate::{
    config::{ServiceKind, ServiceTargetConfig},
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const MAX_RESPONSE_BYTES: usize = 1_048_576;

#[derive(Debug, Clone)]
pub struct ServiceSample {
    pub protocol: &'static str,
    pub manufacturer: &'static str,
    pub model: &'static str,
    pub observations: Vec<ObservedCapability>,
}

pub async fn poll(client: &Client, target: &ServiceTargetConfig) -> Result<ServiceSample> {
    if target.kind == ServiceKind::Qbittorrent {
        return poll_qbittorrent(client, target).await;
    }
    let (request, format) = request(client, target)?;
    let response = request
        .send()
        .await
        .with_context(|| format!("{} request failed", domain(target.kind)))?
        .error_for_status()
        .with_context(|| format!("{} returned an error response", domain(target.kind)))?;
    let bytes = response.bytes().await.context("could not read response")?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        bail!("service response exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    let observations = match format {
        ResponseFormat::Json => {
            let value: Value = serde_json::from_slice(&bytes).context("invalid JSON response")?;
            parse_json(target.kind, &value)
        }
        ResponseFormat::Text => parse_metrics(&String::from_utf8_lossy(&bytes)),
        ResponseFormat::PlexXml => parse_plex(&String::from_utf8_lossy(&bytes)),
        ResponseFormat::PlainText => vec![
            boolean(CapabilityKind::Connectivity, true),
            text(
                CapabilityKind::Text,
                String::from_utf8_lossy(&bytes)
                    .trim()
                    .chars()
                    .take(256)
                    .collect(),
            ),
        ],
    };
    Ok(ServiceSample {
        protocol: domain(target.kind),
        manufacturer: manufacturer(target.kind),
        model: model(target.kind),
        observations,
    })
}

#[derive(Debug, Clone, Copy)]
enum ResponseFormat {
    Json,
    Text,
    PlexXml,
    PlainText,
}

fn request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<(RequestBuilder, ResponseFormat)> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let mut request = client.get(url.clone());
    let format = match target.kind {
        Sonarr | Radarr | Lidarr => {
            request = request.header("X-Api-Key", required_token(target)?);
            ResponseFormat::Json
        }
        Sabnzbd => {
            url.query_pairs_mut()
                .append_pair("mode", "queue")
                .append_pair("output", "json")
                .append_pair("apikey", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Tautulli => {
            url.query_pairs_mut()
                .append_pair("cmd", "get_activity")
                .append_pair("apikey", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Octoprint => {
            request = request.header("X-Api-Key", required_token(target)?);
            ResponseFormat::Json
        }
        Immich => {
            request = request.header("x-api-key", required_token(target)?);
            ResponseFormat::Json
        }
        Nextcloud | Glances => {
            if !target.username.trim().is_empty() {
                request = request.basic_auth(target.username.trim(), Some(target.password.trim()));
            }
            ResponseFormat::Json
        }
        Proxmoxve => {
            request = request.header("Authorization", required_token(target)?);
            ResponseFormat::Json
        }
        Portainer => {
            if !target.token.trim().is_empty() {
                request = request.header("X-API-Key", target.token.trim());
            }
            ResponseFormat::Json
        }
        PiHole => {
            if !target.token.trim().is_empty() {
                url.query_pairs_mut()
                    .append_pair("auth", target.token.trim());
                request = client.get(url);
            }
            ResponseFormat::Json
        }
        Adguard => {
            request = request.basic_auth(target.username.trim(), Some(target.password.trim()));
            ResponseFormat::Json
        }
        Github => {
            request = request.header("User-Agent", "Haven-home-automation");
            if !target.token.trim().is_empty() {
                request = request.bearer_auth(target.token.trim());
            }
            ResponseFormat::Json
        }
        GitlabCi => {
            if !target.token.trim().is_empty() {
                request = request.header("PRIVATE-TOKEN", target.token.trim());
            }
            ResponseFormat::Json
        }
        UptimeKuma => {
            if !target.token.trim().is_empty() {
                url.query_pairs_mut()
                    .append_pair("api_key", target.token.trim());
                request = client.get(url);
            }
            ResponseFormat::Text
        }
        Emby => {
            if !target.token.trim().is_empty() {
                request = request.header("X-Emby-Token", target.token.trim());
            }
            ResponseFormat::Json
        }
        Seerr => {
            request = request.header("X-Api-Key", required_token(target)?);
            ResponseFormat::Json
        }
        Ombi => {
            request = request.header("ApiKey", required_token(target)?);
            ResponseFormat::Json
        }
        PaperlessNgx => {
            request = request.header(
                "Authorization",
                format!("Token {}", required_token(target)?),
            );
            ResponseFormat::Json
        }
        Volumio | Owntone => ResponseFormat::Json,
        Plex => {
            url.query_pairs_mut()
                .append_pair("X-Plex-Token", required_token(target)?);
            request = client.get(url);
            ResponseFormat::PlexXml
        }
        UptimeRobot => {
            request = client
                .post(url)
                .form(&[("api_key", required_token(target)?), ("format", "json")]);
            ResponseFormat::Json
        }
        Prometheus => ResponseFormat::Json,
        Influxdb => {
            if !target.token.trim().is_empty() {
                request = request.header("Authorization", format!("Token {}", target.token.trim()));
            }
            ResponseFormat::Json
        }
        Sentry | Cloudflare | Tailscale => {
            request = request.bearer_auth(required_token(target)?);
            ResponseFormat::Json
        }
        Opnsense => {
            request = request.basic_auth(target.username.trim(), Some(target.password.trim()));
            ResponseFormat::Json
        }
        Syncthing => {
            request = request.header("X-API-Key", required_token(target)?);
            ResponseFormat::Json
        }
        Qbittorrent => unreachable!("qBittorrent uses its authenticated two-step poll"),
        MetNo | Nws => {
            request = request.header("User-Agent", "Haven/0.1 home-automation");
            ResponseFormat::Json
        }
        Openweathermap => {
            url.query_pairs_mut()
                .append_pair("appid", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Accuweather | Tomorrowio => {
            url.query_pairs_mut()
                .append_pair("apikey", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Weatherflow | Waqi => {
            url.query_pairs_mut()
                .append_pair("token", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        MeteoFrance => {
            request = request.bearer_auth(required_token(target)?);
            ResponseFormat::Json
        }
        Aemet => {
            url.query_pairs_mut()
                .append_pair("api_key", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Airnow => {
            url.query_pairs_mut()
                .append_pair("API_KEY", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Openuv => {
            request = request.header("x-access-token", required_token(target)?);
            ResponseFormat::Json
        }
        Buienradar | Smhi | Ipma | ForecastSolar => ResponseFormat::Json,
        Openexchangerates => {
            url.query_pairs_mut()
                .append_pair("app_id", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        AlphaVantage | Etherscan | Lastfm => {
            url.query_pairs_mut()
                .append_pair("apikey", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        SteamOnline | Youtube => {
            url.query_pairs_mut()
                .append_pair("key", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Discogs | Reddit => {
            request = request
                .bearer_auth(required_token(target)?)
                .header("User-Agent", "Haven/0.1 home-automation");
            ResponseFormat::Json
        }
        Twitch => {
            request = request
                .bearer_auth(required_token(target)?)
                .header("Client-Id", target.username.trim());
            ResponseFormat::Json
        }
        Lichess => {
            if !target.token.trim().is_empty() {
                request = request.bearer_auth(target.token.trim());
            }
            ResponseFormat::Json
        }
        Opensky => {
            if !target.username.trim().is_empty() {
                request = request.basic_auth(target.username.trim(), Some(target.password.trim()));
            }
            ResponseFormat::Json
        }
        Bitcoin | Coinbase | Kraken | ChessCom | Iss | UsgsEarthquakesFeed | Gdacs => {
            request = request.header("User-Agent", "Haven/0.1 home-automation");
            ResponseFormat::Json
        }
        Ecowitt | AmbientStation => {
            url.query_pairs_mut()
                .append_pair("api_key", required_token(target)?)
                .append_pair("application_key", target.password.trim());
            request = client.get(url);
            ResponseFormat::Json
        }
        Airthings | Awair | Sense | Smappee => {
            request = request.bearer_auth(required_token(target)?);
            ResponseFormat::Json
        }
        Purpleair => {
            request = request.header("X-API-Key", required_token(target)?);
            ResponseFormat::Json
        }
        Airly => {
            request = request.header("apikey", required_token(target)?);
            ResponseFormat::Json
        }
        Co2signal => {
            request = request.header("auth-token", required_token(target)?);
            ResponseFormat::Json
        }
        Tibber => {
            request = client
                .post(url)
                .bearer_auth(required_token(target)?)
                .json(&serde_json::json!({"query":"{viewer{homes{currentSubscription{priceInfo{current{total energy tax}}}}}}"}));
            ResponseFormat::Json
        }
        Flume => {
            request = request
                .bearer_auth(required_token(target)?)
                .header("Flume-Client-ID", target.username.trim());
            ResponseFormat::Json
        }
        Homewizard | Airgradient | Luftdaten | AirvisualPro => ResponseFormat::Json,
        Dropbox => {
            request = client
                .post(url)
                .bearer_auth(required_token(target)?)
                .json(&serde_json::json!({}));
            ResponseFormat::Json
        }
        Notion => {
            request = client
                .post(url)
                .bearer_auth(required_token(target)?)
                .header("Notion-Version", "2022-06-28")
                .json(&serde_json::json!({}));
            ResponseFormat::Json
        }
        Nextdns => {
            request = request.header("X-Api-Key", required_token(target)?);
            ResponseFormat::Json
        }
        Duckdns => {
            url.query_pairs_mut()
                .append_pair("token", required_token(target)?);
            request = client.get(url);
            ResponseFormat::PlainText
        }
        Onedrive | OnedriveForBusiness | GoogleDrive | GoogleSheets | GoogleTasks | Todoist
        | Mealie | Tractive | GoogleMail | Fitbit | Withings | Dexcom | Monzo | Starlingbank => {
            request = request.bearer_auth(required_token(target)?);
            ResponseFormat::Json
        }
        GoogleTravelTime => {
            url.query_pairs_mut()
                .append_pair("key", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        HereTravelTime => {
            url.query_pairs_mut()
                .append_pair("apiKey", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        NederlandseSpoorwegen | Delijn => {
            request = request.header("Ocp-Apim-Subscription-Key", required_token(target)?);
            ResponseFormat::Json
        }
        TransportNsw => {
            request = request.header(
                "Authorization",
                format!("apikey {}", required_token(target)?),
            );
            ResponseFormat::Json
        }
        UkTransport => {
            url.query_pairs_mut()
                .append_pair("app_key", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Mta => {
            request = request.header("x-api-key", required_token(target)?);
            ResponseFormat::Json
        }
        Rejseplanen | Rmvtransport => {
            url.query_pairs_mut()
                .append_pair("accessId", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Vasttrafik => {
            request = request.bearer_auth(required_token(target)?);
            ResponseFormat::Json
        }
        WazeTravelTime | SwissPublicTransport | EnturPublicTransport | LondonUnderground | Nmbs
        | IrishRailTransport | Citybikes => {
            request = request.header("User-Agent", "Haven/0.1 home-automation");
            ResponseFormat::Json
        }
        EnphaseEnvoy | GrowattServer | Powerwall | Wallbox | VictronGx | Homevolt
        | KostalPlenticore | Apsystems => {
            request = request.bearer_auth(required_token(target)?);
            ResponseFormat::Json
        }
        Solaredge | Emoncms => {
            url.query_pairs_mut()
                .append_pair("api_key", required_token(target)?);
            request = client.get(url);
            ResponseFormat::Json
        }
        Solax => {
            request = request.header("tokenId", required_token(target)?);
            ResponseFormat::Json
        }
        Pvoutput => {
            request = request
                .header("X-Pvoutput-Apikey", required_token(target)?)
                .header("X-Pvoutput-SystemId", target.username.trim());
            ResponseFormat::Json
        }
        Fronius | Sma | TeslaWallConnector | Iotawatt | Youless => ResponseFormat::Json,
    };
    Ok((request, format))
}

fn path(kind: ServiceKind) -> &'static str {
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
        MetNo | Openweathermap | Accuweather | Tomorrowio | Weatherflow | Nws | Buienradar
        | MeteoFrance | Aemet | Smhi | Ipma | Waqi | Airnow | Openuv | ForecastSolar => "",
        Bitcoin | Coinbase | Openexchangerates | AlphaVantage | Etherscan | Kraken
        | SteamOnline | Lastfm | Twitch | Youtube | Discogs | Reddit | Lichess | ChessCom | Iss
        | Opensky | UsgsEarthquakesFeed | Gdacs => "",
        Homewizard | Ecowitt | Airgradient | Airthings | Purpleair | AmbientStation | Luftdaten
        | AirvisualPro | Awair | Airly | Co2signal | Tibber | Sense | Smappee | Flume => "",
        Dropbox | Onedrive | OnedriveForBusiness | GoogleDrive | GoogleSheets | GoogleTasks
        | Todoist | Mealie | Tractive | Notion | GoogleMail | Fitbit | Withings | Dexcom
        | Monzo | Starlingbank | Nextdns | Duckdns => "",
        WazeTravelTime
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
        | Citybikes => "",
        EnphaseEnvoy | Fronius | Solaredge | Sma | GrowattServer | Powerwall
        | TeslaWallConnector | Wallbox | VictronGx | Homevolt | Solax | KostalPlenticore
        | Apsystems | Pvoutput | Iotawatt | Emoncms | Youless => "",
    }
}

fn endpoint(target: &ServiceTargetConfig, suffix: &str) -> Result<Url> {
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

fn required_token(target: &ServiceTargetConfig) -> Result<&str> {
    if target.token.trim().is_empty() {
        bail!("missing API token");
    }
    Ok(target.token.trim())
}

fn parse_json(kind: ServiceKind, value: &Value) -> Vec<ObservedCapability> {
    use ServiceKind::*;
    let mut result = vec![boolean(CapabilityKind::Connectivity, true)];
    match kind {
        Sonarr | Radarr | Lidarr => {
            push_text(&mut result, value, &["/version"], CapabilityKind::Text);
            push_text(
                &mut result,
                value,
                &["/branch"],
                CapabilityKind::Enumeration,
            );
        }
        Sabnzbd => {
            push_text(
                &mut result,
                value,
                &["/queue/status"],
                CapabilityKind::Enumeration,
            );
            push_number(
                &mut result,
                value,
                &["/queue/noofslots"],
                CapabilityKind::Count,
                None,
            );
            push_number(
                &mut result,
                value,
                &["/queue/kbpersec"],
                CapabilityKind::DataRate,
                Some("kB/s"),
            );
        }
        Tautulli => {
            push_number(
                &mut result,
                value,
                &["/response/data/stream_count"],
                CapabilityKind::Count,
                None,
            );
            push_number(
                &mut result,
                value,
                &["/response/data/total_bandwidth"],
                CapabilityKind::DataRate,
                Some("kb/s"),
            );
        }
        Octoprint => {
            push_text(&mut result, value, &["/server"], CapabilityKind::Text);
            push_text(
                &mut result,
                value,
                &["/api"],
                CapabilityKind::SettingsRevision,
            );
        }
        Immich => {
            let version = ["major", "minor", "patch"]
                .iter()
                .filter_map(|key| value.get(key)?.as_u64())
                .map(|part| part.to_string())
                .collect::<Vec<_>>();
            if version.len() == 3 {
                result.push(text(CapabilityKind::Text, version.join(".")));
            }
        }
        Nextcloud => {
            push_text(
                &mut result,
                value,
                &["/versionstring"],
                CapabilityKind::Text,
            );
            if let Some(maintenance) = value.pointer("/maintenance").and_then(Value::as_bool) {
                result.push(boolean(CapabilityKind::Problem, maintenance));
            }
        }
        Proxmoxve => {
            push_text(&mut result, value, &["/data/version"], CapabilityKind::Text);
            push_text(
                &mut result,
                value,
                &["/data/release"],
                CapabilityKind::SettingsRevision,
            );
        }
        Portainer => {
            push_text(&mut result, value, &["/Version"], CapabilityKind::Text);
            push_number(
                &mut result,
                value,
                &["/InstanceID"],
                CapabilityKind::Count,
                None,
            );
        }
        Glances => {
            push_text(
                &mut result,
                value,
                &["/system/hr_name", "/system/os_name"],
                CapabilityKind::Text,
            );
            push_number(
                &mut result,
                value,
                &["/uptime/seconds"],
                CapabilityKind::Uptime,
                Some("s"),
            );
            push_number(
                &mut result,
                value,
                &["/cpu/total"],
                CapabilityKind::CpuUsage,
                Some("%"),
            );
            push_number(
                &mut result,
                value,
                &["/mem/percent"],
                CapabilityKind::MemoryUsage,
                Some("%"),
            );
        }
        PiHole => {
            push_text(
                &mut result,
                value,
                &["/status"],
                CapabilityKind::Enumeration,
            );
            push_number(
                &mut result,
                value,
                &["/dns_queries_today"],
                CapabilityKind::Count,
                None,
            );
            push_number(
                &mut result,
                value,
                &["/ads_percentage_today"],
                CapabilityKind::LoadPercentage,
                Some("%"),
            );
        }
        Adguard => {
            push_number(
                &mut result,
                value,
                &["/num_dns_queries"],
                CapabilityKind::Count,
                None,
            );
            push_number(
                &mut result,
                value,
                &["/num_blocked_filtering"],
                CapabilityKind::LoadAverage,
                None,
            );
        }
        Github | GitlabCi => {
            push_text(
                &mut result,
                value,
                &["/name", "/path_with_namespace"],
                CapabilityKind::Text,
            );
            push_number(
                &mut result,
                value,
                &["/open_issues_count", "/open_issues"],
                CapabilityKind::Count,
                None,
            );
            push_text(
                &mut result,
                value,
                &["/updated_at", "/last_activity_at"],
                CapabilityKind::Timestamp,
            );
        }
        UptimeKuma => {}
        Emby => {
            push_text(&mut result, value, &["/ServerName"], CapabilityKind::Text);
            push_text(
                &mut result,
                value,
                &["/Version"],
                CapabilityKind::SettingsRevision,
            );
        }
        Seerr | Ombi => {
            push_text(
                &mut result,
                value,
                &["/version", "/versionString"],
                CapabilityKind::Text,
            );
        }
        PaperlessNgx => {
            push_number(
                &mut result,
                value,
                &["/documents_total", "/documents_inbox"],
                CapabilityKind::Count,
                None,
            );
        }
        Volumio => {
            push_text(
                &mut result,
                value,
                &["/systemversion", "/version"],
                CapabilityKind::Text,
            );
        }
        Owntone => {
            push_text(
                &mut result,
                value,
                &["/library_name", "/name"],
                CapabilityKind::Text,
            );
            push_text(
                &mut result,
                value,
                &["/version"],
                CapabilityKind::SettingsRevision,
            );
        }
        Plex => {}
        UptimeRobot => {
            push_number(
                &mut result,
                value,
                &["/account/monitor_limit"],
                CapabilityKind::Count,
                None,
            );
        }
        Prometheus => {
            push_text(&mut result, value, &["/data/version"], CapabilityKind::Text);
            push_text(
                &mut result,
                value,
                &["/data/revision"],
                CapabilityKind::SettingsRevision,
            );
        }
        Influxdb => {
            push_text(
                &mut result,
                value,
                &["/status"],
                CapabilityKind::Enumeration,
            );
            push_text(&mut result, value, &["/version"], CapabilityKind::Text);
        }
        Sentry => {
            push_text(&mut result, value, &["/version"], CapabilityKind::Text);
        }
        Cloudflare => {
            let success = value
                .pointer("/success")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            result.push(boolean(CapabilityKind::Problem, !success));
            push_text(
                &mut result,
                value,
                &["/result/status"],
                CapabilityKind::Enumeration,
            );
        }
        Tailscale => {
            if let Some(devices) = value.pointer("/devices").and_then(Value::as_array) {
                result.push(number(CapabilityKind::Count, devices.len() as f64, None));
            }
        }
        Opnsense => {
            push_text(
                &mut result,
                value,
                &["/status"],
                CapabilityKind::Enumeration,
            );
        }
        Syncthing => {
            push_text(&mut result, value, &["/myID"], CapabilityKind::Text);
            push_number(
                &mut result,
                value,
                &["/uptime"],
                CapabilityKind::Uptime,
                Some("s"),
            );
        }
        Qbittorrent => {}
        MetNo => parse_weather_values(
            &mut result,
            value,
            &[
                (
                    "/properties/timeseries/0/data/instant/details/air_temperature",
                    CapabilityKind::Temperature,
                    Some("°C"),
                ),
                (
                    "/properties/timeseries/0/data/instant/details/relative_humidity",
                    CapabilityKind::Humidity,
                    Some("%"),
                ),
                (
                    "/properties/timeseries/0/data/instant/details/air_pressure_at_sea_level",
                    CapabilityKind::AtmosphericPressure,
                    Some("hPa"),
                ),
                (
                    "/properties/timeseries/0/data/instant/details/wind_speed",
                    CapabilityKind::WindSpeed,
                    Some("m/s"),
                ),
            ],
        ),
        Openweathermap => parse_weather_values(
            &mut result,
            value,
            &[
                ("/main/temp", CapabilityKind::Temperature, Some("K")),
                ("/main/humidity", CapabilityKind::Humidity, Some("%")),
                (
                    "/main/pressure",
                    CapabilityKind::AtmosphericPressure,
                    Some("hPa"),
                ),
                ("/wind/speed", CapabilityKind::WindSpeed, Some("m/s")),
            ],
        ),
        Accuweather => parse_weather_values(
            &mut result,
            value,
            &[
                (
                    "/0/Temperature/Metric/Value",
                    CapabilityKind::Temperature,
                    Some("°C"),
                ),
                ("/0/RelativeHumidity", CapabilityKind::Humidity, Some("%")),
                (
                    "/0/Pressure/Metric/Value",
                    CapabilityKind::AtmosphericPressure,
                    Some("hPa"),
                ),
                (
                    "/0/Wind/Speed/Metric/Value",
                    CapabilityKind::WindSpeed,
                    Some("km/h"),
                ),
            ],
        ),
        Tomorrowio => parse_weather_values(
            &mut result,
            value,
            &[
                (
                    "/data/values/temperature",
                    CapabilityKind::Temperature,
                    Some("°C"),
                ),
                ("/data/values/humidity", CapabilityKind::Humidity, Some("%")),
                (
                    "/data/values/pressureSeaLevel",
                    CapabilityKind::AtmosphericPressure,
                    Some("hPa"),
                ),
                (
                    "/data/values/windSpeed",
                    CapabilityKind::WindSpeed,
                    Some("m/s"),
                ),
            ],
        ),
        Weatherflow => parse_weather_values(
            &mut result,
            value,
            &[
                (
                    "/obs/0/air_temperature",
                    CapabilityKind::Temperature,
                    Some("°C"),
                ),
                (
                    "/obs/0/relative_humidity",
                    CapabilityKind::Humidity,
                    Some("%"),
                ),
                (
                    "/obs/0/station_pressure",
                    CapabilityKind::AtmosphericPressure,
                    Some("hPa"),
                ),
                ("/obs/0/wind_avg", CapabilityKind::WindSpeed, Some("m/s")),
            ],
        ),
        Nws => parse_weather_values(
            &mut result,
            value,
            &[
                (
                    "/properties/temperature/value",
                    CapabilityKind::Temperature,
                    Some("°C"),
                ),
                (
                    "/properties/relativeHumidity/value",
                    CapabilityKind::Humidity,
                    Some("%"),
                ),
                (
                    "/properties/barometricPressure/value",
                    CapabilityKind::AtmosphericPressure,
                    Some("Pa"),
                ),
                (
                    "/properties/windSpeed/value",
                    CapabilityKind::WindSpeed,
                    Some("km/h"),
                ),
            ],
        ),
        Buienradar => parse_weather_values(
            &mut result,
            value,
            &[
                (
                    "/actual/stationmeasurements/0/temperature",
                    CapabilityKind::Temperature,
                    Some("°C"),
                ),
                (
                    "/actual/stationmeasurements/0/humidity",
                    CapabilityKind::Humidity,
                    Some("%"),
                ),
                (
                    "/actual/stationmeasurements/0/airpressure",
                    CapabilityKind::AtmosphericPressure,
                    Some("hPa"),
                ),
                (
                    "/actual/stationmeasurements/0/windspeed",
                    CapabilityKind::WindSpeed,
                    Some("m/s"),
                ),
            ],
        ),
        MeteoFrance | Aemet | Smhi | Ipma => parse_weather_values(
            &mut result,
            value,
            &[
                ("/temperature", CapabilityKind::Temperature, Some("°C")),
                ("/humidity", CapabilityKind::Humidity, Some("%")),
                (
                    "/pressure",
                    CapabilityKind::AtmosphericPressure,
                    Some("hPa"),
                ),
                ("/wind_speed", CapabilityKind::WindSpeed, Some("m/s")),
            ],
        ),
        Waqi => parse_weather_values(
            &mut result,
            value,
            &[
                ("/data/aqi", CapabilityKind::Aqi, None),
                ("/data/iaqi/pm25/v", CapabilityKind::Pm25, Some("µg/m³")),
                ("/data/iaqi/pm10/v", CapabilityKind::Pm10, Some("µg/m³")),
            ],
        ),
        Airnow => {
            parse_weather_values(&mut result, value, &[("/0/AQI", CapabilityKind::Aqi, None)])
        }
        Openuv => parse_weather_values(
            &mut result,
            value,
            &[("/result/uv", CapabilityKind::UvIndex, None)],
        ),
        ForecastSolar => {
            if let Some(watts) = first_object_number(value.pointer("/result/watts")) {
                result.push(number(CapabilityKind::Power, watts, Some("W")));
            }
            if let Some(watt_hours) = first_object_number(value.pointer("/result/watt_hours_day")) {
                result.push(number(CapabilityKind::Energy, watt_hours, Some("Wh")));
            }
        }
        Bitcoin => push_number(
            &mut result,
            value,
            &["/bpi/USD/rate_float", "/bitcoin/usd"],
            CapabilityKind::Monetary,
            Some("USD"),
        ),
        Coinbase => push_number(
            &mut result,
            value,
            &["/data/rates/USD", "/data/amount"],
            CapabilityKind::Monetary,
            Some("USD"),
        ),
        Openexchangerates => push_number(
            &mut result,
            value,
            &["/rates/GBP", "/rates/USD"],
            CapabilityKind::Monetary,
            None,
        ),
        AlphaVantage => push_number(
            &mut result,
            value,
            &["/Global Quote/05. price"],
            CapabilityKind::Monetary,
            Some("USD"),
        ),
        Etherscan => push_number(
            &mut result,
            value,
            &["/result"],
            CapabilityKind::Monetary,
            Some("wei"),
        ),
        Kraken => push_number(
            &mut result,
            value,
            &["/result/XXBTZUSD/c/0", "/result/XBTUSD/c/0"],
            CapabilityKind::Monetary,
            Some("USD"),
        ),
        SteamOnline => push_number(
            &mut result,
            value,
            &["/response/player_count"],
            CapabilityKind::Count,
            None,
        ),
        Lastfm => {
            push_number(
                &mut result,
                value,
                &["/recenttracks/@attr/total"],
                CapabilityKind::Count,
                None,
            );
            push_text(
                &mut result,
                value,
                &["/recenttracks/track/0/name"],
                CapabilityKind::Media,
            );
        }
        Twitch | Youtube | Discogs | Reddit => {
            let count = match kind {
                Twitch => value
                    .pointer("/data")
                    .and_then(Value::as_array)
                    .map(Vec::len),
                Youtube => value
                    .pointer("/pageInfo/totalResults")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize),
                Discogs => value
                    .pointer("/pagination/items")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize),
                Reddit => value
                    .pointer("/data/dist")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize),
                _ => None,
            };
            if let Some(count) = count {
                result.push(number(CapabilityKind::Count, count as f64, None));
            }
        }
        Lichess => {
            let count = value
                .pointer("/playing")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            result.push(number(CapabilityKind::Count, count as f64, None));
        }
        ChessCom => {
            push_text(&mut result, value, &["/username"], CapabilityKind::Text);
            push_number(
                &mut result,
                value,
                &["/player_id"],
                CapabilityKind::Count,
                None,
            );
        }
        Iss => push_number(
            &mut result,
            value,
            &["/number", "/timestamp"],
            CapabilityKind::Count,
            None,
        ),
        Opensky => {
            if let Some(states) = value.pointer("/states").and_then(Value::as_array) {
                result.push(number(CapabilityKind::Count, states.len() as f64, None));
            }
        }
        UsgsEarthquakesFeed | Gdacs => {
            if let Some(features) = value.pointer("/features").and_then(Value::as_array) {
                result.push(number(CapabilityKind::Count, features.len() as f64, None));
            }
        }
        Homewizard | Ecowitt | Airgradient | Airthings | Purpleair | AmbientStation | Luftdaten
        | AirvisualPro | Awair | Airly | Co2signal | Tibber | Sense | Smappee | Flume => {
            parse_environment_values(&mut result, value)
        }
        Dropbox | Onedrive | OnedriveForBusiness | GoogleDrive | GoogleSheets | GoogleTasks
        | Todoist | Mealie | Tractive | Notion | GoogleMail | Fitbit | Withings | Dexcom
        | Monzo | Starlingbank | Nextdns | Duckdns => parse_personal_values(&mut result, value),
        WazeTravelTime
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
        | Citybikes => parse_travel_values(&mut result, value),
        EnphaseEnvoy | Fronius | Solaredge | Sma | GrowattServer | Powerwall
        | TeslaWallConnector | Wallbox | VictronGx | Homevolt | Solax | KostalPlenticore
        | Apsystems | Pvoutput | Iotawatt | Emoncms | Youless => {
            parse_environment_values(&mut result, value)
        }
    }
    result
}

fn parse_metrics(body: &str) -> Vec<ObservedCapability> {
    let mut result = vec![boolean(CapabilityKind::Connectivity, true)];
    let mut up = 0_f64;
    let mut down = 0_f64;
    for line in body.lines().filter(|line| !line.starts_with('#')) {
        let Some((metric, raw_value)) = line.rsplit_once(' ') else {
            continue;
        };
        let Ok(value) = raw_value.trim().parse::<f64>() else {
            continue;
        };
        if metric.starts_with("monitor_status") {
            if value > 0.0 {
                up += 1.0;
            } else {
                down += 1.0;
            }
        }
    }
    result.push(number(CapabilityKind::Count, up, None));
    result.push(boolean(CapabilityKind::Problem, down > 0.0));
    result
}

fn parse_plex(body: &str) -> Vec<ObservedCapability> {
    let mut result = vec![boolean(CapabilityKind::Connectivity, true)];
    for (attribute, kind) in [
        ("version", CapabilityKind::Text),
        ("claimed", CapabilityKind::Enumeration),
    ] {
        if let Some(start) = body.find(&format!("{attribute}=\"")) {
            let value = &body[start + attribute.len() + 2..];
            if let Some(end) = value.find('"') {
                result.push(text(kind, value[..end].to_owned()));
            }
        }
    }
    result
}

fn parse_weather_values(
    output: &mut Vec<ObservedCapability>,
    value: &Value,
    fields: &[(&str, CapabilityKind, Option<&str>)],
) {
    for (pointer, kind, unit) in fields {
        if let Some(value) = value.pointer(pointer).and_then(json_number) {
            output.push(number(kind.clone(), value, *unit));
        }
    }
}

fn parse_environment_values(output: &mut Vec<ObservedCapability>, value: &Value) {
    for (keys, kind, unit) in [
        (
            &["temperature", "temp", "tempf", "tempc"][..],
            CapabilityKind::Temperature,
            Some("°C"),
        ),
        (
            &["humidity", "hum"][..],
            CapabilityKind::Humidity,
            Some("%"),
        ),
        (
            &["co2", "carbon_dioxide"][..],
            CapabilityKind::CarbonDioxide,
            Some("ppm"),
        ),
        (
            &["pm25", "pm2_5", "pm2.5"][..],
            CapabilityKind::Pm25,
            Some("µg/m³"),
        ),
        (&["pm10"][..], CapabilityKind::Pm10, Some("µg/m³")),
        (
            &["voc", "tvoc"][..],
            CapabilityKind::VolatileOrganicCompounds,
            Some("µg/m³"),
        ),
        (
            &["pressure", "baromrelin", "baromabsin"][..],
            CapabilityKind::AtmosphericPressure,
            Some("hPa"),
        ),
        (&["radon"][..], CapabilityKind::Radon, Some("Bq/m³")),
        (&["aqi", "air_quality_index"][..], CapabilityKind::Aqi, None),
        (
            &["power", "active_power_w"][..],
            CapabilityKind::Power,
            Some("W"),
        ),
        (
            &["energy", "total_power_import_kwh"][..],
            CapabilityKind::Energy,
            Some("kWh"),
        ),
        (
            &["flow", "flow_rate"][..],
            CapabilityKind::VolumeFlowRate,
            Some("L/min"),
        ),
        (&["water", "usage"][..], CapabilityKind::Water, Some("L")),
        (&["total", "price"][..], CapabilityKind::Monetary, None),
    ] {
        if let Some(number_value) = find_numeric_key(value, keys, 0) {
            output.push(number(kind, number_value, unit));
        }
    }
}

fn find_numeric_key(value: &Value, keys: &[&str], depth: usize) -> Option<f64> {
    if depth > 12 {
        return None;
    }
    match value {
        Value::Object(object) => {
            for (key, candidate) in object {
                let normalized = key.to_ascii_lowercase().replace(['-', ' '], "_");
                if keys.iter().any(|expected| normalized == *expected)
                    && let Some(number_value) = json_number(candidate)
                {
                    return Some(number_value);
                }
            }
            object
                .values()
                .find_map(|candidate| find_numeric_key(candidate, keys, depth + 1))
        }
        Value::Array(array) => array
            .iter()
            .find_map(|candidate| find_numeric_key(candidate, keys, depth + 1)),
        _ => None,
    }
}

fn parse_personal_values(output: &mut Vec<ObservedCapability>, value: &Value) {
    if let Some(name) = find_text_key(value, &["name", "display_name", "email", "domain"], 0) {
        output.push(text(CapabilityKind::Text, name));
    }
    for (keys, kind, unit) in [
        (
            &["quota", "used", "storage_used", "size"][..],
            CapabilityKind::DataSize,
            Some("B"),
        ),
        (
            &["count", "total", "result_size_estimate"][..],
            CapabilityKind::Count,
            None,
        ),
        (
            &["battery", "battery_level"][..],
            CapabilityKind::Battery,
            Some("%"),
        ),
        (
            &["distance", "distance_m"][..],
            CapabilityKind::Distance,
            Some("m"),
        ),
        (
            &["glucose", "glucose_value"][..],
            CapabilityKind::BloodGlucoseConcentration,
            Some("mg/dL"),
        ),
        (
            &["weight", "weight_kg"][..],
            CapabilityKind::Weight,
            Some("kg"),
        ),
        (&["balance", "amount"][..], CapabilityKind::Monetary, None),
    ] {
        if let Some(number_value) = find_numeric_key(value, keys, 0) {
            output.push(number(kind, number_value, unit));
        }
    }
    if output.len() == 1
        && let Some(array) = value.as_array()
    {
        output.push(number(CapabilityKind::Count, array.len() as f64, None));
    }
}

fn find_text_key(value: &Value, keys: &[&str], depth: usize) -> Option<String> {
    if depth > 12 {
        return None;
    }
    match value {
        Value::Object(object) => {
            for (key, candidate) in object {
                let normalized = key.to_ascii_lowercase().replace(['-', ' '], "_");
                if keys.iter().any(|expected| normalized == *expected)
                    && let Some(text_value) = candidate.as_str()
                {
                    return Some(text_value.to_owned());
                }
            }
            object
                .values()
                .find_map(|candidate| find_text_key(candidate, keys, depth + 1))
        }
        Value::Array(array) => array
            .iter()
            .find_map(|candidate| find_text_key(candidate, keys, depth + 1)),
        _ => None,
    }
}

fn parse_travel_values(output: &mut Vec<ObservedCapability>, value: &Value) {
    for (keys, kind, unit) in [
        (
            &["duration", "travel_time", "duration_in_traffic", "time"][..],
            CapabilityKind::Duration,
            Some("s"),
        ),
        (
            &["distance", "distance_meters", "length"][..],
            CapabilityKind::Distance,
            Some("m"),
        ),
        (
            &["delay", "delay_seconds"][..],
            CapabilityKind::Duration,
            Some("s"),
        ),
        (
            &["available_bikes", "bikes", "departures", "count"][..],
            CapabilityKind::Count,
            None,
        ),
    ] {
        if let Some(number_value) = find_numeric_key(value, keys, 0) {
            output.push(number(kind, number_value, unit));
        }
    }
    if output.len() == 1 {
        let count = value
            .as_array()
            .map(Vec::len)
            .or_else(|| value.as_object().map(serde_json::Map::len));
        if let Some(count) = count {
            output.push(number(CapabilityKind::Count, count as f64, None));
        }
    }
}

async fn poll_qbittorrent(client: &Client, target: &ServiceTargetConfig) -> Result<ServiceSample> {
    let login_url = endpoint(target, "api/v2/auth/login")?;
    let login = client
        .post(login_url)
        .form(&[
            ("username", target.username.trim()),
            ("password", target.password.trim()),
        ])
        .send()
        .await
        .context("qBittorrent login failed")?
        .error_for_status()
        .context("qBittorrent rejected login")?;
    let login_body = login
        .text()
        .await
        .context("invalid qBittorrent login response")?;
    if !login_body.trim().eq_ignore_ascii_case("ok.") {
        bail!("qBittorrent rejected credentials");
    }
    let version = client
        .get(endpoint(target, "api/v2/app/version")?)
        .send()
        .await
        .context("qBittorrent version request failed")?
        .error_for_status()
        .context("qBittorrent version request was rejected")?
        .text()
        .await
        .context("invalid qBittorrent version response")?;
    if version.len() > 128 {
        bail!("qBittorrent version response was too large");
    }
    Ok(ServiceSample {
        protocol: domain(target.kind),
        manufacturer: manufacturer(target.kind),
        model: model(target.kind),
        observations: vec![
            boolean(CapabilityKind::Connectivity, true),
            text(CapabilityKind::Text, version.trim().to_owned()),
        ],
    })
}

fn push_text(
    output: &mut Vec<ObservedCapability>,
    value: &Value,
    pointers: &[&str],
    kind: CapabilityKind,
) {
    if let Some(text_value) = pointers
        .iter()
        .find_map(|pointer| value.pointer(pointer))
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_u64().map(|value| value.to_string()))
        })
    {
        output.push(text(kind, text_value));
    }
}

fn push_number(
    output: &mut Vec<ObservedCapability>,
    value: &Value,
    pointers: &[&str],
    kind: CapabilityKind,
    unit: Option<&str>,
) {
    if let Some(number_value) = pointers
        .iter()
        .find_map(|pointer| value.pointer(pointer))
        .and_then(json_number)
    {
        output.push(number(kind, number_value, unit));
    }
}

fn json_number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str()?.replace(',', "").parse().ok())
        .filter(|value| value.is_finite())
}

fn first_object_number(value: Option<&Value>) -> Option<f64> {
    value?.as_object()?.values().find_map(json_number)
}

fn boolean(kind: CapabilityKind, value: bool) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable: false,
        options: Vec::new(),
    }
}

fn number(kind: CapabilityKind, value: f64, unit: Option<&str>) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable: false,
        options: Vec::new(),
    }
}

fn text(kind: CapabilityKind, value: String) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Text(value),
        unit: None,
        writable: false,
        options: Vec::new(),
    }
}

pub fn domain(kind: ServiceKind) -> &'static str {
    use ServiceKind::*;
    match kind {
        Sonarr => "sonarr",
        Radarr => "radarr",
        Lidarr => "lidarr",
        Sabnzbd => "sabnzbd",
        Tautulli => "tautulli",
        Octoprint => "octoprint",
        Immich => "immich",
        Nextcloud => "nextcloud",
        Proxmoxve => "proxmoxve",
        Portainer => "portainer",
        Glances => "glances",
        PiHole => "pi_hole",
        Adguard => "adguard",
        Github => "github",
        GitlabCi => "gitlab_ci",
        UptimeKuma => "uptime_kuma",
        Emby => "emby",
        Seerr => "overseerr",
        Ombi => "ombi",
        PaperlessNgx => "paperless_ngx",
        Volumio => "volumio",
        Owntone => "forked_daapd",
        Plex => "plex",
        UptimeRobot => "uptimerobot",
        Prometheus => "prometheus",
        Influxdb => "influxdb",
        Sentry => "sentry",
        Cloudflare => "cloudflare",
        Tailscale => "tailscale",
        Opnsense => "opnsense",
        Syncthing => "syncthing",
        Qbittorrent => "qbittorrent",
        MetNo => "met",
        Openweathermap => "openweathermap",
        Accuweather => "accuweather",
        Tomorrowio => "tomorrowio",
        Weatherflow => "weatherflow",
        Nws => "nws",
        Buienradar => "buienradar",
        MeteoFrance => "meteo_france",
        Aemet => "aemet",
        Smhi => "smhi",
        Ipma => "ipma",
        Waqi => "waqi",
        Airnow => "airnow",
        Openuv => "openuv",
        ForecastSolar => "forecast_solar",
        Bitcoin => "bitcoin",
        Coinbase => "coinbase",
        Openexchangerates => "openexchangerates",
        AlphaVantage => "alpha_vantage",
        Etherscan => "etherscan",
        Kraken => "kraken",
        SteamOnline => "steam_online",
        Lastfm => "lastfm",
        Twitch => "twitch",
        Youtube => "youtube",
        Discogs => "discogs",
        Reddit => "reddit",
        Lichess => "lichess",
        ChessCom => "chess_com",
        Iss => "iss",
        Opensky => "opensky",
        UsgsEarthquakesFeed => "usgs_earthquakes_feed",
        Gdacs => "gdacs",
        Homewizard => "homewizard",
        Ecowitt => "ecowitt",
        Airgradient => "airgradient",
        Airthings => "airthings",
        Purpleair => "purpleair",
        AmbientStation => "ambient_station",
        Luftdaten => "luftdaten",
        AirvisualPro => "airvisual_pro",
        Awair => "awair",
        Airly => "airly",
        Co2signal => "co2signal",
        Tibber => "tibber",
        Sense => "sense",
        Smappee => "smappee",
        Flume => "flume",
        Dropbox => "dropbox",
        Onedrive => "onedrive",
        OnedriveForBusiness => "onedrive_for_business",
        GoogleDrive => "google_drive",
        GoogleSheets => "google_sheets",
        GoogleTasks => "google_tasks",
        Todoist => "todoist",
        Mealie => "mealie",
        Tractive => "tractive",
        Notion => "notion",
        GoogleMail => "google_mail",
        Fitbit => "fitbit",
        Withings => "withings",
        Dexcom => "dexcom",
        Monzo => "monzo",
        Starlingbank => "starlingbank",
        Nextdns => "nextdns",
        Duckdns => "duckdns",
        WazeTravelTime => "waze_travel_time",
        GoogleTravelTime => "google_travel_time",
        HereTravelTime => "here_travel_time",
        SwissPublicTransport => "swiss_public_transport",
        NederlandseSpoorwegen => "nederlandse_spoorwegen",
        EnturPublicTransport => "entur_public_transport",
        TransportNsw => "transport_nsw",
        UkTransport => "uk_transport",
        LondonUnderground => "london_underground",
        Mta => "mta",
        Rejseplanen => "rejseplanen",
        Vasttrafik => "vasttrafik",
        Rmvtransport => "rmvtransport",
        Delijn => "delijn",
        Nmbs => "nmbs",
        IrishRailTransport => "irish_rail_transport",
        Citybikes => "citybikes",
        EnphaseEnvoy => "enphase_envoy",
        Fronius => "fronius",
        Solaredge => "solaredge",
        Sma => "sma",
        GrowattServer => "growatt_server",
        Powerwall => "powerwall",
        TeslaWallConnector => "tesla_wall_connector",
        Wallbox => "wallbox",
        VictronGx => "victron_gx",
        Homevolt => "homevolt",
        Solax => "solax",
        KostalPlenticore => "kostal_plenticore",
        Apsystems => "apsystems",
        Pvoutput => "pvoutput",
        Iotawatt => "iotawatt",
        Emoncms => "emoncms",
        Youless => "youless",
    }
}

fn manufacturer(kind: ServiceKind) -> &'static str {
    use ServiceKind::*;
    match kind {
        Sonarr | Radarr | Lidarr => "Servarr",
        Sabnzbd => "SABnzbd",
        Tautulli => "Tautulli",
        Octoprint => "OctoPrint",
        Immich => "Immich",
        Nextcloud => "Nextcloud",
        Proxmoxve => "Proxmox",
        Portainer => "Portainer",
        Glances => "Glances",
        PiHole => "Pi-hole",
        Adguard => "AdGuard",
        Github => "GitHub",
        GitlabCi => "GitLab",
        UptimeKuma => "Uptime Kuma",
        Emby => "Emby",
        Seerr => "Seerr",
        Ombi => "Ombi",
        PaperlessNgx => "Paperless-ngx",
        Volumio => "Volumio",
        Owntone => "OwnTone",
        Plex => "Plex",
        UptimeRobot => "UptimeRobot",
        Prometheus => "Prometheus",
        Influxdb => "InfluxData",
        Sentry => "Sentry",
        Cloudflare => "Cloudflare",
        Tailscale => "Tailscale",
        Opnsense => "OPNsense",
        Syncthing => "Syncthing",
        Qbittorrent => "qBittorrent",
        MetNo => "MET Norway",
        Openweathermap => "OpenWeather",
        Accuweather => "AccuWeather",
        Tomorrowio => "Tomorrow.io",
        Weatherflow => "WeatherFlow",
        Nws => "National Weather Service",
        Buienradar => "Buienradar",
        MeteoFrance => "Météo-France",
        Aemet => "AEMET",
        Smhi => "SMHI",
        Ipma => "IPMA",
        Waqi => "WAQI",
        Airnow => "AirNow",
        Openuv => "OpenUV",
        ForecastSolar => "Forecast.Solar",
        Bitcoin => "Bitcoin",
        Coinbase => "Coinbase",
        Openexchangerates => "Open Exchange Rates",
        AlphaVantage => "Alpha Vantage",
        Etherscan => "Etherscan",
        Kraken => "Kraken",
        SteamOnline => "Steam",
        Lastfm => "Last.fm",
        Twitch => "Twitch",
        Youtube => "YouTube",
        Discogs => "Discogs",
        Reddit => "Reddit",
        Lichess => "Lichess",
        ChessCom => "Chess.com",
        Iss => "Open Notify",
        Opensky => "OpenSky Network",
        UsgsEarthquakesFeed => "USGS",
        Gdacs => "GDACS",
        Homewizard => "HomeWizard",
        Ecowitt => "Ecowitt",
        Airgradient => "AirGradient",
        Airthings => "Airthings",
        Purpleair => "PurpleAir",
        AmbientStation => "Ambient Weather",
        Luftdaten => "Sensor.Community",
        AirvisualPro => "IQAir",
        Awair => "Awair",
        Airly => "Airly",
        Co2signal => "Electricity Maps",
        Tibber => "Tibber",
        Sense => "Sense",
        Smappee => "Smappee",
        Flume => "Flume",
        Dropbox => "Dropbox",
        Onedrive | OnedriveForBusiness => "Microsoft",
        GoogleDrive | GoogleSheets | GoogleTasks | GoogleMail => "Google",
        Todoist => "Todoist",
        Mealie => "Mealie",
        Tractive => "Tractive",
        Notion => "Notion",
        Fitbit => "Fitbit",
        Withings => "Withings",
        Dexcom => "Dexcom",
        Monzo => "Monzo",
        Starlingbank => "Starling Bank",
        Nextdns => "NextDNS",
        Duckdns => "Duck DNS",
        WazeTravelTime => "Waze",
        GoogleTravelTime => "Google Maps",
        HereTravelTime => "HERE",
        SwissPublicTransport => "Swiss public transport",
        NederlandseSpoorwegen => "Nederlandse Spoorwegen",
        EnturPublicTransport => "Entur",
        TransportNsw => "Transport NSW",
        UkTransport => "Transport API",
        LondonUnderground => "Transport for London",
        Mta => "MTA",
        Rejseplanen => "Rejseplanen",
        Vasttrafik => "Västtrafik",
        Rmvtransport => "RMV",
        Delijn => "De Lijn",
        Nmbs => "NMBS",
        IrishRailTransport => "Irish Rail",
        Citybikes => "CityBikes",
        EnphaseEnvoy => "Enphase",
        Fronius => "Fronius",
        Solaredge => "SolarEdge",
        Sma => "SMA",
        GrowattServer => "Growatt",
        Powerwall | TeslaWallConnector => "Tesla",
        Wallbox => "Wallbox",
        VictronGx => "Victron",
        Homevolt => "Homevolt",
        Solax => "SolaX",
        KostalPlenticore => "Kostal",
        Apsystems => "APsystems",
        Pvoutput => "PVOutput",
        Iotawatt => "IoTaWatt",
        Emoncms => "Emoncms",
        Youless => "YouLess",
    }
}

fn model(kind: ServiceKind) -> &'static str {
    use ServiceKind::*;
    match kind {
        Sonarr => "TV library manager",
        Radarr => "Movie library manager",
        Lidarr => "Music library manager",
        Sabnzbd => "Usenet downloader",
        Tautulli => "Media analytics",
        Octoprint => "3D printer controller",
        Immich => "Photo server",
        Nextcloud => "Personal cloud",
        Proxmoxve => "Virtualization platform",
        Portainer => "Container manager",
        Glances => "System monitor",
        PiHole | Adguard => "DNS filtering",
        Github | GitlabCi => "Source repository",
        UptimeKuma => "Service monitor",
        Emby | Plex => "Media server",
        Seerr | Ombi => "Media request manager",
        PaperlessNgx => "Document archive",
        Volumio | Owntone => "Music server",
        UptimeRobot | Prometheus | Influxdb | Sentry => "Observability service",
        Cloudflare => "Network edge",
        Tailscale => "Private network",
        Opnsense => "Network firewall",
        Syncthing => "File synchronisation",
        Qbittorrent => "Torrent downloader",
        MetNo | Openweathermap | Accuweather | Tomorrowio | Weatherflow | Nws | Buienradar
        | MeteoFrance | Aemet | Smhi | Ipma => "Weather service",
        Waqi | Airnow => "Air-quality service",
        Openuv => "UV forecast service",
        ForecastSolar => "Solar forecast service",
        Bitcoin | Coinbase | Openexchangerates | AlphaVantage | Etherscan | Kraken => {
            "Financial data service"
        }
        SteamOnline | Lastfm | Twitch | Youtube | Discogs | Reddit | Lichess | ChessCom => {
            "Community data service"
        }
        Iss | Opensky => "Position data service",
        UsgsEarthquakesFeed | Gdacs => "Hazard data service",
        Homewizard | Sense | Smappee => "Energy monitor",
        Ecowitt | Airgradient | Airthings | Purpleair | AmbientStation | Luftdaten
        | AirvisualPro | Awair | Airly => "Environmental monitor",
        Co2signal | Tibber => "Energy data service",
        Flume => "Water monitor",
        Dropbox | Onedrive | OnedriveForBusiness | GoogleDrive => "Cloud storage",
        GoogleSheets | GoogleTasks | Todoist | Notion | GoogleMail => "Productivity service",
        Mealie => "Recipe service",
        Tractive => "Pet tracker",
        Fitbit | Withings | Dexcom => "Health data service",
        Monzo | Starlingbank => "Banking data service",
        Nextdns | Duckdns => "DNS service",
        WazeTravelTime | GoogleTravelTime | HereTravelTime => "Travel-time service",
        SwissPublicTransport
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
        | IrishRailTransport => "Public transport service",
        Citybikes => "Bike-share service",
        EnphaseEnvoy | Fronius | Solaredge | Sma | GrowattServer | Powerwall | VictronGx
        | Homevolt | Solax | KostalPlenticore | Apsystems | Pvoutput => "Solar and storage system",
        TeslaWallConnector | Wallbox => "EV charger",
        Iotawatt | Emoncms | Youless => "Energy monitor",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            id: "service".into(),
            name: "Service".into(),
            kind,
            base_url: "https://service.example.test/root".into(),
            token: "token".into(),
            username: "haven".into(),
            password: "secret".into(),
        }
    }

    #[test]
    fn every_service_builds_an_authenticated_bounded_request() {
        let client = Client::new();
        for kind in [
            ServiceKind::Sonarr,
            ServiceKind::Radarr,
            ServiceKind::Lidarr,
            ServiceKind::Sabnzbd,
            ServiceKind::Tautulli,
            ServiceKind::Octoprint,
            ServiceKind::Immich,
            ServiceKind::Nextcloud,
            ServiceKind::Proxmoxve,
            ServiceKind::Portainer,
            ServiceKind::Glances,
            ServiceKind::PiHole,
            ServiceKind::Adguard,
            ServiceKind::Github,
            ServiceKind::GitlabCi,
            ServiceKind::UptimeKuma,
            ServiceKind::Emby,
            ServiceKind::Seerr,
            ServiceKind::Ombi,
            ServiceKind::PaperlessNgx,
            ServiceKind::Volumio,
            ServiceKind::Owntone,
            ServiceKind::Plex,
            ServiceKind::UptimeRobot,
            ServiceKind::Prometheus,
            ServiceKind::Influxdb,
            ServiceKind::Sentry,
            ServiceKind::Cloudflare,
            ServiceKind::Tailscale,
            ServiceKind::Opnsense,
            ServiceKind::Syncthing,
            ServiceKind::MetNo,
            ServiceKind::Openweathermap,
            ServiceKind::Accuweather,
            ServiceKind::Tomorrowio,
            ServiceKind::Weatherflow,
            ServiceKind::Nws,
            ServiceKind::Buienradar,
            ServiceKind::MeteoFrance,
            ServiceKind::Aemet,
            ServiceKind::Smhi,
            ServiceKind::Ipma,
            ServiceKind::Waqi,
            ServiceKind::Airnow,
            ServiceKind::Openuv,
            ServiceKind::ForecastSolar,
            ServiceKind::Bitcoin,
            ServiceKind::Coinbase,
            ServiceKind::Openexchangerates,
            ServiceKind::AlphaVantage,
            ServiceKind::Etherscan,
            ServiceKind::Kraken,
            ServiceKind::SteamOnline,
            ServiceKind::Lastfm,
            ServiceKind::Twitch,
            ServiceKind::Youtube,
            ServiceKind::Discogs,
            ServiceKind::Reddit,
            ServiceKind::Lichess,
            ServiceKind::ChessCom,
            ServiceKind::Iss,
            ServiceKind::Opensky,
            ServiceKind::UsgsEarthquakesFeed,
            ServiceKind::Gdacs,
            ServiceKind::Homewizard,
            ServiceKind::Ecowitt,
            ServiceKind::Airgradient,
            ServiceKind::Airthings,
            ServiceKind::Purpleair,
            ServiceKind::AmbientStation,
            ServiceKind::Luftdaten,
            ServiceKind::AirvisualPro,
            ServiceKind::Awair,
            ServiceKind::Airly,
            ServiceKind::Co2signal,
            ServiceKind::Tibber,
            ServiceKind::Sense,
            ServiceKind::Smappee,
            ServiceKind::Flume,
            ServiceKind::Dropbox,
            ServiceKind::Onedrive,
            ServiceKind::OnedriveForBusiness,
            ServiceKind::GoogleDrive,
            ServiceKind::GoogleSheets,
            ServiceKind::GoogleTasks,
            ServiceKind::Todoist,
            ServiceKind::Mealie,
            ServiceKind::Tractive,
            ServiceKind::Notion,
            ServiceKind::GoogleMail,
            ServiceKind::Fitbit,
            ServiceKind::Withings,
            ServiceKind::Dexcom,
            ServiceKind::Monzo,
            ServiceKind::Starlingbank,
            ServiceKind::Nextdns,
            ServiceKind::Duckdns,
            ServiceKind::WazeTravelTime,
            ServiceKind::GoogleTravelTime,
            ServiceKind::HereTravelTime,
            ServiceKind::SwissPublicTransport,
            ServiceKind::NederlandseSpoorwegen,
            ServiceKind::EnturPublicTransport,
            ServiceKind::TransportNsw,
            ServiceKind::UkTransport,
            ServiceKind::LondonUnderground,
            ServiceKind::Mta,
            ServiceKind::Rejseplanen,
            ServiceKind::Vasttrafik,
            ServiceKind::Rmvtransport,
            ServiceKind::Delijn,
            ServiceKind::Nmbs,
            ServiceKind::IrishRailTransport,
            ServiceKind::Citybikes,
            ServiceKind::EnphaseEnvoy,
            ServiceKind::Fronius,
            ServiceKind::Solaredge,
            ServiceKind::Sma,
            ServiceKind::GrowattServer,
            ServiceKind::Powerwall,
            ServiceKind::TeslaWallConnector,
            ServiceKind::Wallbox,
            ServiceKind::VictronGx,
            ServiceKind::Homevolt,
            ServiceKind::Solax,
            ServiceKind::KostalPlenticore,
            ServiceKind::Apsystems,
            ServiceKind::Pvoutput,
            ServiceKind::Iotawatt,
            ServiceKind::Emoncms,
            ServiceKind::Youless,
        ] {
            let (request, _) = request(&client, &target(kind)).unwrap();
            let request = request.build().unwrap();
            assert!(request.url().has_host(), "{} URL", domain(kind));
            assert!(
                request.url().as_str().len() < 2_500,
                "{} URL bound",
                domain(kind)
            );
        }
    }

    #[test]
    fn parses_representative_service_payloads() {
        let servarr = parse_json(
            ServiceKind::Sonarr,
            &serde_json::json!({"version":"4.0.1","branch":"main"}),
        );
        assert_eq!(servarr.len(), 3);
        let pihole = parse_json(
            ServiceKind::PiHole,
            &serde_json::json!({"status":"enabled","dns_queries_today":120,"ads_percentage_today":35.0}),
        );
        assert_eq!(pihole.len(), 4);
        let metrics = parse_metrics(
            "monitor_status{monitor_name=\"Haven\"} 1\nmonitor_status{monitor_name=\"NAS\"} 0\n",
        );
        assert_eq!(metrics.len(), 3);
        let plex = parse_plex(r#"<MediaContainer version="1.41.3" claimed="1"/>"#);
        assert_eq!(plex.len(), 3);
        let met = parse_json(
            ServiceKind::MetNo,
            &serde_json::json!({"properties":{"timeseries":[{"data":{"instant":{"details":{"air_temperature":12.5,"relative_humidity":70.0,"air_pressure_at_sea_level":1012.0,"wind_speed":2.3}}}}]}}),
        );
        assert_eq!(met.len(), 5);
        let environment = parse_json(
            ServiceKind::Airgradient,
            &serde_json::json!({"temperature":21.4,"humidity":48,"co2":612,"pm02":4}),
        );
        assert_eq!(environment.len(), 4);
    }

    #[tokio::test]
    async fn poll_executes_and_parses_a_real_http_exchange() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 2_048];
            let length = stream.read(&mut request).await.unwrap();
            let request = String::from_utf8_lossy(&request[..length]);
            assert!(request.starts_with("GET /api/v3/system/status HTTP/1.1"));
            assert!(request.to_ascii_lowercase().contains("x-api-key: token"));
            let body = r#"{"version":"4.0.1","branch":"main"}"#;
            stream
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .await
                    .unwrap();
        });

        let mut target = target(ServiceKind::Sonarr);
        target.base_url = format!("http://{address}");
        let sample = poll(&Client::new(), &target).await.unwrap();
        assert_eq!(sample.protocol, "sonarr");
        assert_eq!(sample.observations.len(), 3);
        server.await.unwrap();
    }

    #[tokio::test]
    async fn qbittorrent_login_session_precedes_version_poll() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut login, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 2_048];
            let length = login.read(&mut request).await.unwrap();
            let request_text = String::from_utf8_lossy(&request[..length]);
            assert!(request_text.starts_with("POST /api/v2/auth/login HTTP/1.1"));
            login
                    .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\nSet-Cookie: SID=test; Path=/\r\nContent-Length: 3\r\n\r\nOk.")
                    .await
                    .unwrap();

            let (mut version, _) = listener.accept().await.unwrap();
            let length = version.read(&mut request).await.unwrap();
            let request_text = String::from_utf8_lossy(&request[..length]);
            assert!(request_text.starts_with("GET /api/v2/app/version HTTP/1.1"));
            assert!(request_text.contains("SID=test"));
            version
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nv5.0.1")
                .await
                .unwrap();
        });

        let mut target = target(ServiceKind::Qbittorrent);
        target.base_url = format!("http://{address}");
        let client = Client::builder().cookie_store(true).build().unwrap();
        let sample = poll(&client, &target).await.unwrap();
        assert_eq!(sample.protocol, "qbittorrent");
        assert_eq!(sample.observations.len(), 2);
        server.await.unwrap();
    }
}

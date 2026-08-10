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

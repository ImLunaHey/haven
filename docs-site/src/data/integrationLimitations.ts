const readOnlyMonitorDomains = [
  "sonarr", "radarr", "lidarr", "sabnzbd", "tautulli", "octoprint", "immich",
  "nextcloud", "proxmoxve", "portainer", "glances", "pi_hole", "adguard", "github",
  "gitlab_ci", "uptime_kuma", "emby", "overseerr", "ombi", "paperless_ngx", "volumio",
  "forked_daapd", "plex", "uptimerobot", "prometheus", "influxdb", "sentry", "cloudflare",
  "tailscale", "opnsense", "syncthing", "qbittorrent", "met", "openweathermap",
  "accuweather", "tomorrowio", "weatherflow", "nws", "buienradar", "meteo_france",
  "aemet", "smhi", "ipma", "waqi", "airnow", "openuv", "forecast_solar", "bitcoin",
  "coinbase", "openexchangerates", "alpha_vantage", "etherscan", "kraken", "steam_online",
  "lastfm", "twitch", "youtube", "discogs", "reddit", "lichess", "chess_com", "iss",
  "opensky", "usgs_earthquakes_feed", "gdacs", "homewizard", "ecowitt", "airgradient",
  "airthings", "purpleair", "ambient_station", "luftdaten", "airvisual_pro", "awair",
  "airly", "co2signal", "tibber", "sense", "smappee", "flume", "dropbox", "onedrive",
  "onedrive_for_business", "google_drive", "google_sheets", "google_tasks", "todoist",
  "mealie", "tractive", "notion", "google_mail", "fitbit", "withings", "dexcom", "monzo",
  "starlingbank", "nextdns", "duckdns", "waze_travel_time", "google_travel_time",
  "here_travel_time", "swiss_public_transport", "nederlandse_spoorwegen",
  "entur_public_transport", "transport_nsw", "uk_transport", "london_underground", "mta",
  "rejseplanen", "vasttrafik", "rmvtransport", "delijn", "nmbs", "irish_rail_transport",
  "citybikes", "enphase_envoy", "fronius", "solaredge", "sma", "growatt_server",
  "powerwall", "tesla_wall_connector", "wallbox", "victron_gx", "homevolt", "solax",
  "kostal_plenticore", "apsystems", "pvoutput", "iotawatt", "emoncms", "youless",
] as const;

const outboundOnlyNotificationDomains = [
  "discord", "slack", "telegram_bot", "pushover", "pushbullet", "ntfy", "apprise",
  "mailgun", "sendgrid", "twilio_sms", "clicksend", "simplepush", "pushsafer",
  "signal_messenger", "matrix", "mastodon", "prowl", "joaoapps_join",
] as const;

export const integrationLimitations = new Map<string, string>([
  ...readOnlyMonitorDomains.map(
    (domain) => [
      domain,
      "Read-only polling works, but provider-native discovery, account setup, realtime events and commands are not complete.",
    ] as const),
  ...outboundOnlyNotificationDomains.map(
    (domain) => [
      domain,
      "Outbound delivery works, but provider-native setup, inbound events and management are not complete.",
    ] as const),
]);

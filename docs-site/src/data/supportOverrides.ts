import type { SupportOverride } from "./types";
import { integrationLimitations } from "./integrationLimitations";
import { nativeRecipeSupport } from "./nativeRecipeSupport";

const implementedClaims = {
  ...nativeRecipeSupport,
  google_translate: {
    level: "supported",
    summary:
      "Opt-in cloud speech supports upstream languages and dialects, bounded opaque audio caching, browser preview, Cast/DLNA playback and typed unattended announcement actions.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  backup: {
    level: "supported",
    summary: "Versioned whole-home export and validated restore are built into Haven.",
    evidence: "SUPPORT.md#platform-features",
  },
  bluetooth: {
    level: "partial",
    summary:
      "Native passive scanning and standard GATT environmental/battery values work; proprietary profiles still need typed codecs and device verification.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  bthome: {
    level: "supported",
    summary:
      "BTHome v2 discovery, the current object table, encrypted advertisements and replay protection work natively.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  ibeacon: {
    level: "supported",
    summary:
      "Native Apple manufacturer-data scanning uses stable UUID/major/minor identities and publishes presence, RSSI and calibrated distance through discovery, history, automations and realtime UI without a bridge.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  ipp: {
    level: "supported",
    summary:
      "Native IPP/IPPS mDNS discovery and bounded binary requests publish printer state, jobs, uptime, notices, attention, and aligned supply levels through a rich live printer panel.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  rpi_power: {
    level: "supported",
    summary:
      "Native Raspberry Pi voltage and firmware diagnostics publish current and sticky under-voltage, throttling, frequency and thermal state through discovery, automations, realtime updates and a rich power-health panel.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  snmp: {
    level: "supported",
    summary:
      "Native SNMPv1/v2c/v3 polling supports authenticated and encrypted scalar reads, typed transforms, the complete RFC1902 SET wire-type surface, and bounded MAC-table presence walks. Secret-safe hot-reload setup, availability, history, automations, realtime state and a real local UDP-agent acceptance test cover the full integration boundary.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  roku: {
    level: "supported",
    summary:
      "Native local ECP discovery, device/app/playback state, app launching, TV power and volume keys, media transport, full navigation and a responsive remote work without a Roku account or cloud dependency.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  playstation_network: {
    level: "partial",
    summary:
      "Read-only NPSSO authentication and bounded polling expose registered platforms, online state, current game, profile, Plus status and trophy progress through Haven's normal device pipeline. Live account certification remains.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  smartthings: {
    level: "partial",
    summary: "Native account polling preserves stable device and location/room metadata, suggests matching Haven rooms without automatic moves, and supports status, health, common capabilities and commands. OAuth, subscriptions and live certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  switchbot_cloud: {
    level: "partial",
    summary:
      "Signed account polling and capability-aware controls cover advertised locks, curtains, blind tilts, roller shades, garage openers and radiator thermostats; webhooks, offline operation and physical-device certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  overkiz: {
    level: "partial",
    summary:
      "Official TaHoma local developer mode provides setup inventory, a renewable event listener and advertised controls for reported openings, heating and security devices; uncommon widgets and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  flo: {
    level: "partial",
    summary:
      "Native account polling, expiring-token refresh, water telemetry, leak state and confirmed shutoff-valve controls work; provider connectivity and representative-device certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  doorbird: {
    level: "partial",
    summary:
      "Direct LAN identity, snapshots, doorbell/motion monitoring, protected reported relays and bounded browser-to-device G.711 talkback work; physical-device and continuous low-latency audio certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  nuki: {
    level: "partial",
    summary:
      "Direct Bridge inventory, renewable callbacks with poll recovery, lock and Door Sensor state, battery/keypad health, Opener ring activity and protected confirmed controls work locally. Unbridged products, keypad-user identity and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  bosch_shc: {
    level: "partial",
    summary:
      "Direct certificate-authenticated local inventory and events cover reported heating, covers, contacts, leaks, alarms, siren state, switches and energy with protected confirmed safety controls. Camera media, uncommon services and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  tuya: {
    level: "partial",
    summary: "Official regional OpenAPI signing, token lifecycle, linked-user inventory, common data-point mapping and commands work natively; a real linked project and representative devices still need certification.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  tplink: {
    level: "partial",
    summary: "Direct legacy Kasa and authenticated KLAP v1/v2 polling and commands work locally. Legacy and RSA-keyed encrypted discovery verify stable hardware identity and persist confirmed DHCP migrations; SMART AES firmware and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  reolink: {
    level: "partial",
    summary: "Direct camera/NVR inventory, stable channel UIDs, snapshots, detections, battery, floodlight, siren and exact PTZ presets work. Renewable local PullPoint events, origin-locked private RTSP live view, bounded retained recording playback, session renewal, partial-channel recovery and ONVIF deduplication are implemented; physical certification remains.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  roborock: {
    level: "partial",
    summary: "Regional email-code login and encrypted MQTT V1 status and cleaning controls work; other protocol generations, maps, consumables, fan mode and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  ring: {
    level: "partial",
    summary: "Verification-code OAuth, rotating tokens, account inventory, dings, snapshots and advertised camera/chime/intercom controls work; push, WebRTC, recordings and alarm sensors remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  homekit_controller: {
    level: "partial",
    summary:
      "Native HAP-over-IP and Bluetooth pairing, state subscriptions, commands and persisted availability lifecycle are implemented; representative physical accessories still need certification.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  input_boolean: {
    level: "supported",
    summary: "Persisted boolean helpers are editable in the UI and trigger the normal automation pipeline.",
    evidence: "SUPPORT.md#platform-features",
  },
  input_number: {
    level: "supported",
    summary: "Persisted number helpers enforce configurable minimum, maximum, step and unit metadata.",
    evidence: "SUPPORT.md#platform-features",
  },
  input_datetime: {
    level: "supported",
    summary: "Persisted date, time and combined datetime helpers have native controls and backend validation.",
    evidence: "SUPPORT.md#platform-features",
  },
  input_select: {
    level: "supported",
    summary: "Persisted select helpers enforce unique configured options through native controls and automations.",
    evidence: "SUPPORT.md#platform-features",
  },
  input_text: {
    level: "supported",
    summary: "Persisted text helpers support length limits, regular-expression validation and password presentation.",
    evidence: "SUPPORT.md#platform-features",
  },
  input_button: {
    level: "supported",
    summary: "Button helpers emit a fresh typed event on every press for automation triggers.",
    evidence: "SUPPORT.md#platform-features",
  },
  counter: {
    level: "supported",
    summary: "Persisted bounded counters support native numeric controls, scenes and automations.",
    evidence: "SUPPORT.md#platform-features",
  },
  threshold: {
    level: "supported",
    summary: "Numeric above, below and in-range threshold helpers recalculate through the event pipeline.",
    evidence: "SUPPORT.md#platform-features",
  },
  min_max: {
    level: "supported",
    summary: "Multi-source min, max, mean, median, sum and range helpers update in realtime.",
    evidence: "SUPPORT.md#platform-features",
  },
  derivative: {
    level: "supported",
    summary: "Rolling time-aware rates of change are calculated from persisted observations.",
    evidence: "SUPPORT.md#platform-features",
  },
  integration: {
    level: "supported",
    summary: "Trapezoidal integrals support second, minute, hour and day time bases.",
    evidence: "SUPPORT.md#platform-features",
  },
  filter: {
    level: "supported",
    summary: "Configurable rolling-mean filters smooth noisy numeric capabilities locally.",
    evidence: "SUPPORT.md#platform-features",
  },
  trend: {
    level: "supported",
    summary: "Rolling slope helpers expose rising or falling state as automation-ready booleans.",
    evidence: "SUPPORT.md#platform-features",
  },
  group: {
    level: "supported",
    summary: "Boolean capability groups support explicit any/all semantics and update through normal events.",
    evidence: "SUPPORT.md#platform-features",
  },
  mold_indicator: {
    level: "supported",
    summary: "Local temperature, humidity and outdoor-temperature inputs produce bounded mold-risk percentages.",
    evidence: "SUPPORT.md#platform-features",
  },
  compensation: {
    level: "supported",
    summary: "Finite polynomial coefficients correct numeric capabilities without arbitrary executable code.",
    evidence: "SUPPORT.md#platform-features",
  },
  bayesian: {
    level: "supported",
    summary: "Weighted boolean observations produce a configurable probability-threshold binary state.",
    evidence: "SUPPORT.md#platform-features",
  },
  proximity: {
    level: "supported",
    summary: "The nearest absolute value across configured distance sources updates locally in realtime.",
    evidence: "SUPPORT.md#platform-features",
  },
  history_stats: {
    level: "supported",
    summary: "Persisted observations provide active time, activation count and active-ratio helpers.",
    evidence: "SUPPORT.md#platform-features",
  },
  template: {
    level: "supported",
    summary: "A safe structured model covers numeric aggregation and boolean any/all templates without user code.",
    evidence: "SUPPORT.md#platform-features",
  },
  tod: {
    level: "supported",
    summary: "Timezone-aware ranges, including ranges across midnight, publish live binary state.",
    evidence: "SUPPORT.md#platform-features",
  },
  workday: {
    level: "supported",
    summary: "Configured local weekdays and explicit date exclusions update without a cloud calendar.",
    evidence: "SUPPORT.md#platform-features",
  },
  holiday: {
    level: "supported",
    summary: "Validated local holiday dates publish timezone-aware automation-ready state.",
    evidence: "SUPPORT.md#platform-features",
  },
  random: {
    level: "supported",
    summary: "Bounded finite random helpers refresh locally each minute and use the state/history pipeline.",
    evidence: "SUPPORT.md#platform-features",
  },
  generic_thermostat: {
    level: "supported",
    summary: "Temperature targets and two-sided hysteresis drive any writable boolean actuator through its real adapter.",
    evidence: "SUPPORT.md#platform-features",
  },
  generic_hygrostat: {
    level: "supported",
    summary: "Humidity targets and two-sided hysteresis drive any writable boolean actuator through its real adapter.",
    evidence: "SUPPORT.md#platform-features",
  },
  timer: {
    level: "supported",
    summary: "Persisted countdowns support active, paused and idle states and survive platform checkpoints.",
    evidence: "SUPPORT.md#platform-features",
  },
  alert: {
    level: "supported",
    summary: "Boolean sources create one-shot internal and configured external notifications on activation.",
    evidence: "SUPPORT.md#platform-features",
  },
  discord: {
    level: "supported",
    summary: "Hot-reloaded webhooks deliver Haven automation and system notifications with backend-only credentials.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  slack: {
    level: "supported",
    summary: "Hot-reloaded incoming webhooks deliver Haven automation and system notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  telegram_bot: {
    level: "supported",
    summary: "Bot-token and chat-ID routes deliver plain-text notifications through Telegram's HTTPS API.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  pushover: {
    level: "supported",
    summary: "Application-token and user-key routes deliver titled Pushover notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  pushbullet: {
    level: "supported",
    summary: "Access-token routes deliver titled note pushes through Pushbullet's HTTPS API.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  ntfy: {
    level: "supported",
    summary: "Public or authenticated topics work with ntfy.sh and self-hosted ntfy servers.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  apprise: {
    level: "supported",
    summary: "Hot-reloaded Apprise API routes fan Haven alerts into configured Apprise services.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  mailgun: {
    level: "supported",
    summary: "Authenticated domain endpoints deliver plain-text email notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  sendgrid: {
    level: "supported",
    summary: "Authenticated sender and recipient routes deliver plain-text email notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  twilio_sms: {
    level: "supported",
    summary: "Account SID, auth token and phone routes deliver SMS notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  clicksend: {
    level: "supported",
    summary: "Username, API key and recipient routes deliver SMS notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  simplepush: {
    level: "supported",
    summary: "Simplepush keys deliver titled automation and system notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  pushsafer: {
    level: "supported",
    summary: "Private-key routes deliver titled Pushsafer notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  signal_messenger: {
    level: "supported",
    summary: "A local signal-cli-rest-api endpoint sends notifications between configured numbers.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  matrix: {
    level: "supported",
    summary: "Homeserver, room and access-token routes send Matrix text messages with unique transaction IDs.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  mastodon: {
    level: "supported",
    summary: "Instance URL and access-token routes publish notification statuses through the Mastodon API.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  prowl: {
    level: "supported",
    summary: "API-key routes deliver titled Prowl notifications.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  joaoapps_join: {
    level: "supported",
    summary: "API-key and device-ID routes deliver titled Join pushes.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  sonarr: {
    level: "supported",
    summary: "Direct v3 API polling publishes connectivity, version and branch through Haven's state pipeline.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  radarr: {
    level: "supported",
    summary: "Direct v3 API polling publishes connectivity, version and branch through Haven's state pipeline.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  lidarr: {
    level: "supported",
    summary: "Direct v3 API polling publishes connectivity, version and branch through Haven's state pipeline.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  sabnzbd: {
    level: "supported",
    summary: "Direct API polling publishes queue status, item count and download rate.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  tautulli: {
    level: "supported",
    summary: "Direct API polling publishes active stream count and total bandwidth.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  octoprint: {
    level: "supported",
    summary: "Direct authenticated API polling publishes server and API versions.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  immich: {
    level: "supported",
    summary: "Direct authenticated API polling publishes Immich server version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  nextcloud: {
    level: "supported",
    summary: "Direct local status polling publishes version, connectivity and maintenance state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  proxmoxve: {
    level: "supported",
    summary: "Direct API-token polling publishes Proxmox VE version and release state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  portainer: {
    level: "supported",
    summary: "Direct local API polling publishes instance connectivity and version with optional API-key auth.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  glances: {
    level: "supported",
    summary: "Direct v4 API polling publishes host identity, uptime, CPU and memory use.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  pi_hole: {
    level: "supported",
    summary: "Direct API polling publishes filtering status, DNS query count and blocked percentage.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  adguard: {
    level: "supported",
    summary: "Direct authenticated API polling publishes DNS request and blocked-query totals.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  github: {
    level: "supported",
    summary: "Direct repository API polling publishes identity, open issues and last update.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  gitlab_ci: {
    level: "supported",
    summary: "Direct project API polling publishes identity, open issues and last activity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  uptime_kuma: {
    level: "supported",
    summary: "Direct Prometheus polling publishes monitor totals and problem state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  emby: {
    level: "supported",
    summary: "Direct local API polling publishes media-server identity, version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  overseerr: {
    level: "supported",
    summary: "Direct API-key polling publishes Seerr request-server version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  ombi: {
    level: "supported",
    summary: "Direct API-key polling publishes request-server version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  paperless_ngx: {
    level: "supported",
    summary: "Direct token-authenticated polling publishes document totals and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  volumio: {
    level: "supported",
    summary: "Direct local API polling publishes music-server version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  forked_daapd: {
    level: "supported",
    summary: "Direct local OwnTone API polling publishes library identity, version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  plex: {
    level: "supported",
    summary: "Direct token-authenticated identity polling publishes claimed state and server version.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  uptimerobot: {
    level: "supported",
    summary: "Direct authenticated API polling publishes monitor capacity and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  prometheus: {
    level: "supported",
    summary: "Direct API polling publishes build version, revision and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  influxdb: {
    level: "supported",
    summary: "Direct health polling publishes database status and version with optional token auth.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  sentry: {
    level: "supported",
    summary: "Direct bearer-authenticated API polling publishes service version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  cloudflare: {
    level: "supported",
    summary: "Direct bearer-authenticated token verification publishes status and problem state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  tailscale: {
    level: "supported",
    summary: "Direct API polling publishes tailnet device count and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  opnsense: {
    level: "supported",
    summary: "Direct local API authentication publishes firewall status and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  syncthing: {
    level: "supported",
    summary: "Direct API-key polling publishes node identity, uptime and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  qbittorrent: {
    level: "supported",
    summary: "Native Web API login retains its session and publishes application version and connectivity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  met: {
    level: "supported",
    summary:
      "Native Locationforecast 2.0 compact polling maps detailed hourly conditions, climate, precipitation, clouds, UV, visibility and metric wind into Haven's provider-neutral realtime forecast UI.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  openweathermap: {
    level: "supported",
    summary: "Direct API-key polling publishes temperature, humidity, pressure and wind state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  accuweather: {
    level: "supported",
    summary: "Direct API-key polling publishes metric temperature, humidity, pressure and wind state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  tomorrowio: {
    level: "supported",
    summary: "Direct API-key polling publishes realtime temperature, humidity, pressure and wind state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  weatherflow: {
    level: "supported",
    summary: "Direct token-authenticated observation polling publishes station climate and wind state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  nws: {
    level: "supported",
    summary: "Direct NWS observation polling publishes climate and wind state with the required client identity.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  buienradar: {
    level: "supported",
    summary: "Direct station-feed polling publishes temperature, humidity, pressure and wind state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  meteo_france: {
    level: "supported",
    summary: "Direct bearer-authenticated polling projects climate values into typed state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  aemet: {
    level: "supported",
    summary: "Direct API-key polling projects climate values into typed state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  smhi: {
    level: "supported",
    summary: "Direct public-endpoint polling projects climate values into typed state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  ipma: {
    level: "supported",
    summary: "Direct public-endpoint polling projects climate values into typed state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  waqi: {
    level: "supported",
    summary: "Direct token-authenticated polling publishes AQI, PM2.5 and PM10 state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  airnow: {
    level: "supported",
    summary: "Direct API-key polling publishes official AQI state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  openuv: {
    level: "supported",
    summary: "Direct token-authenticated polling publishes UV-index state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  forecast_solar: {
    level: "supported",
    summary: "Direct forecast polling publishes expected solar power and energy state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  bitcoin: { level: "supported", summary: "Direct price-feed polling publishes typed monetary state.", evidence: "SUPPORT.md#integrations-and-transports" },
  coinbase: { level: "supported", summary: "Direct exchange-rate polling publishes typed monetary state.", evidence: "SUPPORT.md#integrations-and-transports" },
  openexchangerates: { level: "supported", summary: "Direct API-key polling publishes typed currency-rate state.", evidence: "SUPPORT.md#integrations-and-transports" },
  alpha_vantage: { level: "supported", summary: "Direct API-key polling publishes typed market-price state.", evidence: "SUPPORT.md#integrations-and-transports" },
  etherscan: { level: "supported", summary: "Direct API-key polling publishes typed account-value state.", evidence: "SUPPORT.md#integrations-and-transports" },
  kraken: { level: "supported", summary: "Direct public ticker polling publishes typed market-price state.", evidence: "SUPPORT.md#integrations-and-transports" },
  steam_online: { level: "supported", summary: "Direct API polling publishes current game player counts.", evidence: "SUPPORT.md#integrations-and-transports" },
  lastfm: { level: "supported", summary: "Direct API-key polling publishes recent-track identity and totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  twitch: { level: "supported", summary: "Direct OAuth polling publishes matching stream totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  youtube: { level: "supported", summary: "Direct API-key polling publishes matching resource totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  discogs: { level: "supported", summary: "Direct token-authenticated polling publishes collection or search totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  reddit: { level: "supported", summary: "Direct OAuth polling publishes listing totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  lichess: { level: "supported", summary: "Direct API polling publishes active game totals with optional authentication.", evidence: "SUPPORT.md#integrations-and-transports" },
  chess_com: { level: "supported", summary: "Direct public API polling publishes player identity and ID.", evidence: "SUPPORT.md#integrations-and-transports" },
  iss: { level: "supported", summary: "Direct public API polling publishes people or timestamp observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  opensky: { level: "supported", summary: "Direct public or authenticated API polling publishes aircraft totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  usgs_earthquakes_feed: { level: "supported", summary: "Direct GeoJSON feed polling publishes matching earthquake totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  gdacs: { level: "supported", summary: "Direct GeoJSON feed polling publishes active disaster totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  homewizard: { level: "supported", summary: "Direct local API polling publishes typed power, energy, gas and water observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  ecowitt: { level: "supported", summary: "Direct authenticated API polling publishes typed weather-station observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  airgradient: { level: "supported", summary: "Direct local API polling publishes typed climate and air-quality observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  airthings: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed air-quality observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  purpleair: { level: "supported", summary: "Direct API-key polling publishes typed particulate and air-quality observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  ambient_station: { level: "supported", summary: "Direct authenticated API polling publishes typed weather-station observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  luftdaten: { level: "supported", summary: "Direct public Sensor.Community polling publishes typed particulate and climate observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  airvisual_pro: { level: "supported", summary: "Direct local API polling publishes typed air-quality and climate observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  awair: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed air-quality observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  airly: { level: "supported", summary: "Direct API-key polling publishes typed air-quality observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  co2signal: { level: "supported", summary: "Direct token-authenticated polling publishes typed carbon-intensity state.", evidence: "SUPPORT.md#integrations-and-transports" },
  tibber: { level: "supported", summary: "Direct GraphQL polling publishes typed live energy-price state.", evidence: "SUPPORT.md#integrations-and-transports" },
  sense: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  smappee: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  flume: { level: "supported", summary: "Direct authenticated polling publishes typed water and flow state.", evidence: "SUPPORT.md#integrations-and-transports" },
  dropbox: { level: "supported", summary: "Direct bearer-authenticated polling publishes account and storage state.", evidence: "SUPPORT.md#integrations-and-transports" },
  onedrive: { level: "supported", summary: "Direct Microsoft Graph polling publishes drive identity and storage state.", evidence: "SUPPORT.md#integrations-and-transports" },
  onedrive_for_business: { level: "supported", summary: "Direct Microsoft Graph polling publishes business-drive identity and storage state.", evidence: "SUPPORT.md#integrations-and-transports" },
  google_drive: { level: "supported", summary: "Direct OAuth API polling publishes drive identity and storage state.", evidence: "SUPPORT.md#integrations-and-transports" },
  google_sheets: { level: "supported", summary: "Direct OAuth API polling publishes sheet identity and result state.", evidence: "SUPPORT.md#integrations-and-transports" },
  google_tasks: { level: "supported", summary: "Direct OAuth API polling publishes task-list identity and totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  todoist: { level: "supported", summary: "Direct bearer-authenticated polling publishes task identity and totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  mealie: { level: "supported", summary: "Direct bearer-authenticated polling publishes recipe and meal-plan state.", evidence: "SUPPORT.md#integrations-and-transports" },
  tractive: { level: "supported", summary: "Direct bearer-authenticated polling publishes tracker battery and distance state.", evidence: "SUPPORT.md#integrations-and-transports" },
  notion: { level: "supported", summary: "Direct versioned API polling publishes database or page identity and totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  google_mail: { level: "supported", summary: "Direct OAuth API polling publishes mailbox identity and message totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  fitbit: { level: "supported", summary: "Direct OAuth API polling publishes typed health and activity observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  withings: { level: "supported", summary: "Direct OAuth API polling publishes typed health observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  dexcom: { level: "supported", summary: "Direct OAuth API polling publishes typed glucose observations.", evidence: "SUPPORT.md#integrations-and-transports" },
  monzo: { level: "supported", summary: "Direct OAuth API polling publishes typed account-balance state.", evidence: "SUPPORT.md#integrations-and-transports" },
  starlingbank: { level: "supported", summary: "Direct OAuth API polling publishes typed account-balance state.", evidence: "SUPPORT.md#integrations-and-transports" },
  nextdns: { level: "supported", summary: "Direct API-key polling publishes profile identity and query totals.", evidence: "SUPPORT.md#integrations-and-transports" },
  duckdns: { level: "supported", summary: "Direct token-authenticated polling publishes dynamic-DNS result state.", evidence: "SUPPORT.md#integrations-and-transports" },
  waze_travel_time: { level: "supported", summary: "Direct route polling publishes typed duration and distance state.", evidence: "SUPPORT.md#integrations-and-transports" },
  google_travel_time: { level: "supported", summary: "Direct API-key route polling publishes typed duration, delay and distance state.", evidence: "SUPPORT.md#integrations-and-transports" },
  here_travel_time: { level: "supported", summary: "Direct API-key route polling publishes typed duration, delay and distance state.", evidence: "SUPPORT.md#integrations-and-transports" },
  swiss_public_transport: { level: "supported", summary: "Direct public API polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  nederlandse_spoorwegen: { level: "supported", summary: "Direct subscription-key polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  entur_public_transport: { level: "supported", summary: "Direct public API polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  transport_nsw: { level: "supported", summary: "Direct API-key polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  uk_transport: { level: "supported", summary: "Direct API-key polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  london_underground: { level: "supported", summary: "Direct public API polling publishes typed arrival and disruption state.", evidence: "SUPPORT.md#integrations-and-transports" },
  mta: { level: "supported", summary: "Direct API-key polling publishes typed arrival state.", evidence: "SUPPORT.md#integrations-and-transports" },
  rejseplanen: { level: "supported", summary: "Direct access-ID polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  vasttrafik: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  rmvtransport: { level: "supported", summary: "Direct access-ID polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  delijn: { level: "supported", summary: "Direct subscription-key polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  nmbs: { level: "supported", summary: "Direct public API polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  irish_rail_transport: { level: "supported", summary: "Direct public API polling publishes typed departure state.", evidence: "SUPPORT.md#integrations-and-transports" },
  citybikes: { level: "supported", summary: "Direct public API polling publishes typed bike-availability state.", evidence: "SUPPORT.md#integrations-and-transports" },
  enphase_envoy: { level: "supported", summary: "Direct authenticated polling publishes typed solar, grid and storage state.", evidence: "SUPPORT.md#integrations-and-transports" },
  fronius: { level: "supported", summary: "Direct local API polling publishes typed inverter power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  solaredge: { level: "supported", summary: "Direct API-key polling publishes typed solar power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  sma: { level: "supported", summary: "Direct local API polling publishes typed inverter power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  growatt_server: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed solar and storage state.", evidence: "SUPPORT.md#integrations-and-transports" },
  powerwall: { level: "supported", summary: "Direct token-authenticated local polling publishes typed solar, grid and battery state.", evidence: "SUPPORT.md#integrations-and-transports" },
  tesla_wall_connector: { level: "supported", summary: "Direct local API polling publishes typed charging power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  wallbox: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed charger power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  victron_gx: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed solar, battery and grid state.", evidence: "SUPPORT.md#integrations-and-transports" },
  homevolt: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed battery, grid and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  solax: { level: "supported", summary: "Direct token-header polling publishes typed inverter power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  kostal_plenticore: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed inverter and battery state.", evidence: "SUPPORT.md#integrations-and-transports" },
  apsystems: { level: "supported", summary: "Direct bearer-authenticated polling publishes typed inverter power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  pvoutput: { level: "supported", summary: "Direct API/system-key polling publishes typed solar generation state.", evidence: "SUPPORT.md#integrations-and-transports" },
  iotawatt: { level: "supported", summary: "Direct local API polling publishes typed circuit power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  emoncms: { level: "supported", summary: "Direct API-key polling publishes typed power and energy feed state.", evidence: "SUPPORT.md#integrations-and-transports" },
  youless: { level: "supported", summary: "Direct local API polling publishes typed power and energy state.", evidence: "SUPPORT.md#integrations-and-transports" },
  jellyfin: {
    level: "supported",
    summary:
      "Server, library, artwork, sessions, playback control and automation events are verified against the configured local server.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  radio_browser: {
    level: "supported",
    summary:
      "Live popular, search, category, language, country and nearby browsing resolves current web-audio streams and plays them through claimed Cast or DLNA renderers from the Media UI.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  local_calendar: {
    level: "supported",
    summary: "Local calendar events have persisted CRUD APIs and are available to conversation intents.",
    evidence: "SUPPORT.md#platform-features",
  },
  local_todo: {
    level: "supported",
    summary: "Local to-do items have persisted CRUD APIs and are available to conversation intents.",
    evidence: "SUPPORT.md#platform-features",
  },
  matter: {
    level: "partial",
    summary:
      "Haven owns a persistent Matter fabric with reproducibly synced production attestation, automatic bounded commissionable-device discovery, IP/BLE commissioning, multi-admin, live subscriptions, human Basic Information identity, typed commands and standard instantaneous/cumulative energy measurements. The IKEA GRILLPLATS is hardware-verified alongside Apple Home for restart recovery, switching and electrical telemetry; broader product-family certification remains.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  mqtt: {
    level: "partial",
    summary:
      "Broker sessions, Home Assistant discovery, availability, compound devices and bidirectional typed commands work; arbitrary Jinja templates and broad hardware certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  schedule: {
    level: "supported",
    summary:
      "Daily schedules have persisted CRUD APIs and drive restart-safe time automations in the backend.",
    evidence: "SUPPORT.md#platform-features",
  },
  shopping_list: {
    level: "partial",
    summary:
      "Haven provides persisted local to-do lists and conversation commands, but not Home Assistant's Shopping List API contract.",
    evidence: "SUPPORT.md#platform-features",
  },
  smlight: {
    level: "protocol",
    summary:
      "Supported SMLIGHT EFR32 coordinator modes are handled by Haven's native Zigbee lane; the vendor management integration is not reproduced.",
    evidence: "docs/ZIGBEE_SOAK.md",
  },
  statistics: {
    level: "supported",
    summary:
      "Configurable rolling statistics expose mean, median, extrema, sum, range, change, count and standard deviation.",
    evidence: "SUPPORT.md#platform-features",
  },
  sun: {
    level: "supported",
    summary:
      "High-accuracy local solar positioning publishes horizon state, elevation, azimuth, rising direction and the complete dawn/noon/sunset/midnight event set to automations and a rich Planner surface.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  systemmonitor: {
    level: "supported",
    summary:
      "Native hot-reloaded host sampling publishes CPU, memory, disk, load and uptime through typed state, history and realtime updates.",
    evidence: "SUPPORT.md#platform-features",
  },
  open_meteo: {
    level: "supported",
    summary:
      "Native keyless hourly forecasts, WMO condition mapping, caching and realtime refresh are acceptance-tested against the real service.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  ping: {
    level: "supported",
    summary:
      "Hot-reloaded ICMP targets publish reachability and latency through native discovery, typed state, history and realtime updates.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  wake_on_lan: {
    level: "supported",
    summary:
      "Native UDP magic packets, broadcast/port selection, SecureOn, optional Ping connectivity and typed Wake actions work without an external service.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  rest: {
    level: "partial",
    summary:
      "Hot-reloaded JSON resources support authentication, custom headers, JSON Pointer extraction, typed discovery and explicit JSON writes; templates, XML/XPath and multipart bodies remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  rest_command: {
    level: "partial",
    summary:
      "Structured POST, PUT and PATCH commands send raw typed values or named JSON fields through the normal device path; arbitrary templates, forms and multipart payloads remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  nut: {
    level: "supported",
    summary:
      "Native authenticated upsd sessions map UPS health and electrical telemetry, discover the hardware command catalogue, and provide rich guarded controls for battery tests, beepers, loads, outlets and shutdown actions.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  moon: {
    level: "supported",
    summary:
      "A local lunar calendar publishes Home Assistant's same eight phase values through typed discovery and automation-ready state without a cloud service.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  uptime: {
    level: "supported",
    summary:
      "Haven publishes its exact UTC startup timestamp locally through typed discovery, state and automations.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  local_ip: {
    level: "supported",
    summary:
      "The backend reports the LAN address selected by the operating system's active route without an external service.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  cpuspeed: {
    level: "supported",
    summary:
      "Current per-core CPU frequency is sampled locally and published as a typed frequency sensor with host metadata.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  season: {
    level: "supported",
    summary:
      "Meteorological and astronomical four-season tracking follows the configured home hemisphere and runs locally.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  version: {
    level: "supported",
    summary:
      "The running Haven service version is exposed locally through typed discovery and realtime state.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  worldclock: {
    level: "supported",
    summary:
      "Hot-reloaded IANA timezone clocks support configurable display formats and flow through the normal state pipeline.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  thread: {
    level: "supported",
    summary:
      "Native bounded discovery inventories live Thread border agents and mesh identity in realtime; Matter can join Apple-owned meshes through multi-admin or provision Haven-owned credentials over BLE.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  time_date: {
    level: "supported",
    summary:
      "Time, date, time ranges and local solar context are native automation inputs rather than synthetic sensor entities.",
    evidence: "SUPPORT.md#automation-feature-parity",
  },
  unifi: {
    level: "supported",
    summary:
      "Network infrastructure, clients, ports, household presence and PoE energy are verified against the configured local console.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  unifiprotect: {
    level: "partial",
    summary:
      "Camera discovery, private live preview, events and retained media are verified; talkback and management controls blocked by the current account permission remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  utility_meter: {
    level: "supported",
    summary:
      "Positive deltas from cumulative meters are persisted, restart-safe and available to energy, history and automations.",
    evidence: "SUPPORT.md#platform-features",
  },
  zha: {
    level: "partial",
    summary:
      "Haven directly owns supported EFR32 coordinators with formation, pairing, reports, commands, recovery and OTA; the model-quirk catalogue and physical certification remain incomplete.",
    evidence: "docs/ZIGBEE_SOAK.md",
  },
  zwave_js: {
    level: "partial",
    summary:
      "Direct S2/SmartStart inclusion, typed state, commands, healing and NVM recovery are implemented; a region-correct physical radio still needs acceptance testing.",
    evidence: "docs/ZWAVE_ACCEPTANCE.md",
  },
  zwave_me: {
    level: "protocol",
    summary:
      "Standard devices included through a compatible Z-Wave.Me controller use Haven's direct Z-Wave lane; the vendor's separate gateway integration is not implemented.",
    evidence: "docs/ZWAVE_ACCEPTANCE.md",
  },
  leviton_z_wave: {
    level: "protocol",
    summary:
      "Standard Leviton Z-Wave command classes can use Haven's direct Z-Wave lane; model-specific physical certification is still required.",
    evidence: "docs/ZWAVE_ACCEPTANCE.md",
  },
  esphome: {
    level: "partial",
    summary:
      "Native plaintext or Noise-encrypted API connections discover 21 entity families, stream state and availability, reconnect after hot reload, and send typed commands; API services, Bluetooth proxying, voice streams and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  shelly: {
    level: "partial",
    summary:
      "Automatic mDNS onboarding now covers every Wi-Fi generation. Gen1 uses bounded authenticated REST plus multicast CoIoT push reconciliation for typed relays, lights, rollers, inputs, environmental sensors and energy; Gen2+ retains digest-authenticated RPC/WebSocket state and commands. Uncommon model profiles and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  tasmota: {
    level: "partial",
    summary:
      "Native local HTTP state and commands now cover relays, lights, shutters, fans, energy and broad environmental sensors with hot-reloaded setup; MQTT push is also available, while exhaustive firmware-module and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  wled: {
    level: "partial",
    summary:
      "Native local JSON and WebSocket support discovers controllers and LED segments, streams state, reads effects, palettes and presets, and sends typed light commands; untrusted WSS and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  hue: {
    level: "partial",
    summary:
      "Native mDNS bridge discovery, v2 link-button registration, physical-device discovery, room/group lights, scenes, sensors, SSE state and typed light commands are implemented; entertainment streaming and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  wiz: {
    level: "partial",
    summary:
      "Native UDP discovery and push state cover lights, plugs, power, fans, remotes and occupancy with typed light/fan commands and poll recovery; dual-head zoning and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  lifx: {
    level: "partial",
    summary:
      "Official tagged LAN discovery and the bundled firmware-aware product registry provide exact model identity, diagnostics, power, HSBK, infrared and complete legacy/extended linear-zone control. Tile, Candle and Ceiling products expose complete device-chain geometry and typed pixel control. Native on-device Move, Morph, Flame and firmware-gated Ceiling Sky effects expose typed speed, duration, direction and palettes through device, scene and automation editors. LIFX Clean adds live HEV state and controls, LIFX Switch exposes independent local channels, and button-capable Switch, Dimmer, Luna, Mirror and strip products expose atomic haptic plus on/off HSBK backlight configuration. Physical certification remains.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  cast: {
    level: "partial",
    summary:
      "Native mDNS discovery and Cast V2 receiver/media channels provide app, title, playback, progress, source, volume and mute state plus play, pause, stop, volume, mute and validated media loading; groups, queues, app-specific namespaces and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  apple_tv: {
    level: "partial",
    summary:
      "Native Bonjour discovery and a supervised local Companion/AirPlay/RAOP controller provide guided private pairing, push media state, power, playback, navigation, seek, volume and app controls through Haven's standard pipeline. The apartment live-verifies an Apple TV 4K and two HomePod minis; the Apple TV still needs its on-screen PIN flow completed before command hardware certification, and Apple does not share already-paired HomePod climate characteristics.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  upnp: {
    level: "partial",
    summary:
      "Automatic SSDP discovery plus origin-locked native GENA subscriptions provide immediate authoritative WAN telemetry through the shared event pipeline. Owner-only bounded port mapping enumeration, private-LAN add/delete commands, activity records and a responsive live Network surface are implemented; IPv6 discovery and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  dlna_dmr: {
    level: "partial",
    summary:
      "Native AVTransport, RenderingControl and GENA state plus tactile renderer controls are joined by end-to-end library playback. Haven negotiates ConnectionManager sink formats and reads SCPD action catalogues; renderers advertising PrepareForConnection receive allocated transport/rendering instance IDs, single-owner lifecycle tracking and ConnectionComplete cleanup on replacement, failure or stop. Physical certification remains.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  xbox: {
    level: "partial",
    summary:
      "Native local Xbox 360 dashboard presence uses Microsoft's NHED SSDP advertisements for stable discovery, renewable availability, dashboard version and claimable automation state. Exact foreground-title telemetry and physical console certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  dlna_dms: {
    level: "partial",
    summary:
      "Native ContentDirectory browse and metadata decode DIDL-Lite containers, artwork and typed resources. Advertised search/sort capabilities now drive bounded title/artist/album Search actions, native title ordering and responsive TanStack controls; write operations, server-side transcoding and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  sonos: {
    level: "partial",
    summary:
      "Native local discovery, topology, renewable LAN event subscriptions with poll recovery, availability, playback and metadata state, per-player sound controls, grouping, queues, favourites with private artwork, and persistent speaker alarms use Haven's normal event pipeline and a complete responsive Media surface. Home-theatre bond authoring, music-service account setup and physical-player certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  generic: {
    level: "supported",
    summary:
      "Hot-reloaded HTTP(S) snapshot, MJPEG and RTSP/RTSPS cameras support private same-origin proxying, Basic, bearer and RFC 7616 Digest authentication, supervised local transcoding, health and room discovery.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  onvif: {
    level: "partial",
    summary:
      "Native WS-Discovery, WS-Security digest authentication, Device-catalogue Media v1/Media2 negotiation, Media2-only fallback, private snapshots and RTSP proxying, renewable PullPoint events, availability, PTZ and presets run locally. Recording Control inventory and bounded, explicitly closed Recording Search sessions surface archive status, coverage, retention and tracks in the camera detail UI. The Replay service uses opaque public IDs and origin-locked private streams for responsive browser playback. Camera-advertised image ranges, infrared, autofocus and lens-wiper controls publish confirmed state through Haven's normal history, automation and realtime paths. Recorded audio, download/export, talkback and physical certification remain.",
    evidence: "SUPPORT.md#integrations-and-transports",
  },
  roomba: {
    level: "protocol",
    summary:
      "Vacuum state, commands, fan speed and segment jobs exist in the device model and MQTT adapter; the native iRobot transport is not implemented.",
    evidence: "SUPPORT.md#device-and-capability-coverage",
  },
  husqvarna_automower: {
    level: "protocol",
    summary:
      "Mower activity and actions exist in the device model and MQTT adapter; the Husqvarna cloud transport is not implemented.",
    evidence: "SUPPORT.md#device-and-capability-coverage",
  },
} as const satisfies Record<string, SupportOverride>;

export const supportOverrides = Object.fromEntries(
  Object.entries(implementedClaims).map(([domain, claim]): [string, SupportOverride] => {
    const limitation = integrationLimitations.get(domain);
    if (!limitation || claim.level !== "supported") return [domain, claim];
    return [
      domain,
      {
        ...claim,
        level: "partial",
        summary: `${claim.summary} ${limitation}`,
      },
    ];
  }),
) satisfies Record<string, SupportOverride>;

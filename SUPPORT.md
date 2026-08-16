# Haven compatibility matrix

This file is the source of truth for what Haven supports today. “Modelled” means Haven can represent the feature without leaking protocol details into the UI. “Working” means an end-to-end transport or product feature is implemented and tested. A modelled feature is not presented as hardware support until a real adapter can ingest and control it.

The Home Assistant comparison tracks its current developer documentation and integration catalogue. Home Assistant has more than a thousand vendor integrations; matching that catalogue is a long-running compatibility programme, not a single release task.

Legend: ✅ supported for the exact scope described · 🟡 partial/modelled · 🔧 recipe-ready building block · ❌ not implemented · N/A not applicable

“Supported” is reserved for a native, provider-specific path with product setup and focused verification. A generic HTTP request/parser is labelled recipe-ready even when that narrow request is tested and working.

## Sensors and binary sensors

| Capability family | Haven model | Haven transports | Home Assistant |
| --- | --- | --- | --- |
| Temperature, humidity, dew point, pressure, illuminance | ✅ | Virtual devices ✅ · BTHome ✅ · native Zigbee standard reports 🟡 · Matter mappings 🟡 | ✅ |
| Air quality, AQI, CO₂, CO, VOC, PM1/2.5/4/10, radon, ozone, NO/NO₂/N₂O/SO₂ | ✅ | BTHome CO₂/VOC/PM2.5/PM10 ✅ · other adapters 🟡 | ✅ |
| Power, apparent/reactive power, current, voltage, frequency, power factor | ✅ | Virtual devices/BTHome common values ✅ · native Zigbee standard electrical reports 🟡 · Matter mappings 🟡 | ✅ |
| Energy, energy storage/distance, gas, water, volume/storage/flow | ✅ | BTHome common values ✅ · native Zigbee metering reports 🟡 · Matter mappings 🟡 | ✅ |
| Battery, conductivity, data rate/size, distance, duration, irradiance, monetary, pH, precipitation, signal, sound, speed, weight, wind | ✅ | BTHome applicable values ✅ · other adapters 🟡 | ✅ |
| Date, timestamp, uptime, enum and text values | ✅ | BTHome timestamp/text ✅ · other adapters 🟡 | ✅ |
| Battery low/charging, cold/heat, connectivity, door/window/garage/opening | ✅ | BTHome ✅ · Zigbee mappings 🟡 | ✅ |
| Gas, moisture, motion, occupancy, presence, smoke, sound and vibration detection | ✅ | BTHome ✅ · Zigbee/Matter mappings 🟡 | ✅ |
| Lock, moving, plug, power, problem, running, safety and tamper state | ✅ | BTHome ✅ · Zigbee/Matter mappings 🟡 | ✅ |

Haven’s typed capability enum covers every current Home Assistant sensor device class and binary-sensor device class documented in [Sensor entity](https://developers.home-assistant.io/docs/core/entity/sensor/) and [Binary sensor entity](https://developers.home-assistant.io/docs/core/entity/binary-sensor/). The integration boundary validates finite values and converts compatible temperature, pressure, power, energy, electrical, frequency, distance, speed, volume, mass, data, duration, concentration and angle units before state, history or automations evaluate them.

## Device domains

| Domain | Haven | Home Assistant | Notes |
| --- | --- | --- | --- |
| Sensor / binary sensor | ✅ | ✅ | Typed values, history and realtime state |
| Switch / light / fan | ✅ | ✅ | Power, scaled brightness and fan percentage work through explicit virtual devices and multi-property MQTT discovery; native Zigbee also controls and observes color temperature. Full XY/hue/saturation commands and effects remain transport-specific |
| Lock | 🟡 | ✅ | Typed state, virtual-device control, scene/automation actions and BTHome readings work; credentials and hardware command adapters pending |
| Climate | 🟡 | ✅ | Current/target temperature, HVAC action/mode, fan mode and presets work through virtual devices and multi-property MQTT discovery. Bosch SHC, TaHoma and SwitchBot add native provider transports; uncommon modes and representative physical-controller verification remain |
| Media player | ✅ | ✅ | A real Jellyfin server feeds sessions, playback state, metadata, artwork and library browsing; pause/resume/stop/seek/next/previous and play-to-player commands use its local API, while playback events drive typed automations |
| Cover / valve | 🟡 | ✅ | Typed position/tilt/state, responsive controls, scenes and automations use the normal domain pipeline. Bosch SHC, TaHoma, SwitchBot, Shelly, Tasmota and Flo provide real transports; device-specific semantics and physical certification remain |
| Alarm control panel / siren | 🟡 | ✅ | States, siren tone/duration and actions are typed. Bosch SHC and TaHoma supply native transports with protected safety controls; secure code handling, uncommon profiles and physical certification remain |
| Camera / image | 🟡 | ✅ | Real local UniFi Protect inventory, health, JPEG live preview, event timeline, smart-detection types and secured thumbnail/clip playback work. Native ONVIF discovers cameras, negotiates local profiles, privately proxies snapshots/RTSP, receives motion/input events, browses and replays retained recordings, and controls PTZ, presets, advertised image ranges, infrared mode, autofocus and lens wipers. Generic Camera handles manually configured HTTP(S), MJPEG and RTSP/RTSPS sources; individually added virtual cameras provide local test previews. Talkback, recorded audio, download/export and retained ONVIF event media remain |
| Button / event | 🟡 | ✅ | BTHome button/dimmer events decode and repeatedly trigger; MQTT discovery command buttons publish configured press payloads through a dedicated UI control; other hardware adapters remain |
| Number / select / text | ✅ | ✅ | Typed values, range validation, options, dedicated editors and backend command flow work |
| Humidifier / water heater | 🟡 | ✅ | Power, current/target humidity or temperature, and operating modes work through multi-property MQTT discovery; physical-controller verification remains |
| Vacuum / lawn mower | ✅ | ✅ | Typed activity, start/pause/stop/dock, spot cleaning, locate, fan speed and multi-room jobs work through the normal command/event/automation pipeline. Explicit virtual devices, external adapters and Home Assistant-style MQTT discovery are tested; room names remain protocol-independent |
| Device tracker / person / zone | 🟡 | ✅ | Named people can be mapped to stable UniFi clients in hot-reloaded config, while native iBeacon trackers use stable UUID/major/minor identities and emit presence, signal and estimated distance. Network and room signals are fused with sleep/offline grace, unknown confidence and real Home/Away/Night automation transitions. GPS geofencing and arbitrary zones remain |
| Remote / update | 🟡 | ✅ | Command, version, install state and progress are typed; firmware transport pending |
| Weather | ✅ | ✅ | A hot-reloaded provider choice supplies bounded real hourly temperature, daily low, precipitation, wind, humidity, pressure, cloud cover, dew point, UV and visibility where available; the responsive UI is provider-neutral and outages retain the last good forecast instead of fabricating data |
| Calendar / todo | ✅ | ✅ | Persisted CRUD APIs, realtime updates, responsive Planner UI and backup/restore work locally |
| Conversation | ✅ | ✅ | Local typed intents query state and calendars, create to-dos, activate scenes and command devices through the normal backend path |
| Voice assist | 🟡 | ✅ | Conversation/intent API and Google Translate speech announcements work through browser, Cast/DLNA and automation actions; wake-word and speech-to-text input remain |

## Integrations and transports

| Integration | Haven | Home Assistant | Haven status |
| --- | --- | --- | --- |
| Virtual devices | ✅ | N/A | Lights, climate/presence/contact sensors, plugs, fans, locks, cameras, vacuums, mowers and energy meters are added individually, persisted and use the full command/event/history/automation path |
| brrr notifications | 🟡 | N/A | brrr is managed in the same secret-safe destination list as every other notification provider. Shared title/priority/sound/expiry/retry policy maps to native Apple interruption levels, critical volume and APNs expiration; live Apple-device verification requires a user webhook key |
| Native Bluetooth scanner | ✅ | ✅ | Local adapter discovery, guided Settings onboarding and atomically hot-reloaded configuration |
| iBeacon Tracker | ✅ | ✅ | Apple manufacturer advertisements decode directly on the Haven host without a bridge. UUID/major/minor form a stable identity despite rotating BLE addresses; claimed beacons publish typed presence, RSSI and calibrated distance, become absent through a real state event after the configured availability timeout, and use rich discovery/proximity UI plus the normal history, automation and realtime pipeline |
| Internet Printing Protocol (IPP) | ✅ | ✅ | Native mDNS discovers IPP and IPPS printers without a bridge, then bounded binary Get-Printer-Attributes requests publish printer state, accepting-jobs state, queue depth, uptime, notices, attention state and aligned supply levels. Claimed printers have a rich live operations/supplies panel; configuration and TLS policy hot-reload |
| Raspberry Pi Power Supply Checker | ✅ | ✅ | On Raspberry Pi hosts, native Linux `rpi_volt` hardware-monitor alarms or firmware `get_throttled` flags publish current and sticky under-voltage, CPU throttling, frequency-capping and thermal-limit state. The dedicated power-health panel, automation triggers, availability and polling configuration all use the normal hot-reloaded device pipeline; unsupported hosts create no fake device |
| Roku | ✅ | ✅ | Native local ECP discovery validates the responding host and exposes device identity, power, software/network state, installed apps, active app, playback, position and duration. App launch, power, transport, navigation, replay, info and supported TV volume keys use backend commands and refresh through the event pipeline; assigned devices have a responsive full remote with no Roku account or cloud dependency |
| PlayStation Network | 🟡 | ✅ | Read-only NPSSO authentication, bounded token refresh, three-second request pacing, retry backoff and slow-changing account/trophy caching expose each physical console by stable device identity. Account-wide presence and trophies are separate because PSN does not identify which of two same-platform consoles is active. Credentials are redacted, authentication expiry is explicit and service failures mark claimed devices unavailable so history records a gap. The unofficial cloud endpoints and a real account still require live certification; messaging, friends and account mutations are intentionally absent |
| Open-Meteo | ✅ | ✅ | Native keyless UTC hourly forecasts, WMO condition mapping, bounded caching and realtime refresh replace the old synthetic weather endpoint. The real API and Haven endpoint are acceptance-tested; enabling it requires household coordinates |
| Met.no | ✅ | ✅ | Native keyless Locationforecast 2.0 compact polling honours Met.no's identifying User-Agent policy and maps symbol conditions, temperature, daily lows, precipitation, humidity, pressure, cloud cover, dew point, UV, visibility and metric wind into the same bounded realtime forecast contract. Provider and coordinates hot-reload |
| Ping (ICMP) | ✅ | ✅ | Hot-reloaded targets publish reachability and round-trip latency through native discovery and the normal state/history/realtime pipeline. Cross-platform parser tests and the live Haven adapter path are acceptance-tested |
| Wake on LAN | ✅ | ✅ | Native UDP magic packets, configurable broadcast/port, optional SecureOn bytes, optional Ping-backed connectivity, typed Wake actions and automation/scene command routing work without an external service. Packet construction and real UDP delivery are tested |
| System Monitor | ✅ | ✅ | CPU, memory, disk, load and uptime are sampled locally with typed capabilities, hot-reloaded polling, native discovery and the normal state/history/realtime pipeline |
| Generic Camera | ✅ | ✅ | Hot-reloaded HTTP(S) snapshot, stream-only MJPEG and RTSP/RTSPS targets support Basic, bearer or RFC 7616 Digest authentication (including MD5 and SHA-256 challenges), validated custom headers, optional private-CA TLS, backend-only credentials, health state, supervised local FFmpeg snapshots/transcoding, unbounded same-origin streaming, camera inventory and room discovery |
| SmartThings | 🟡 | ✅ | Native versioned REST polling uses a redacted account token, bounded pagination and explicit authentication, permission and rate-limit states. Stable provider device IDs and account location/room IDs and names survive refresh; a matching room name is offered as an onboarding suggestion without moving claimed devices. Inventory, status, health and multi-component commands map common switches, lights, locks, covers, climate controls, fans, sirens, sensors, battery, power and energy through the normal device pipeline. OAuth onboarding, webhook subscriptions and real-account certification remain |
| SwitchBot Cloud | 🟡 | ✅ | Signed API v1.1 requests, redacted account credentials and hot-reloaded bounded polling expose advertised smart locks, curtains, blind tilts, roller shades, garage openers and radiator thermostats through the normal device pipeline. Lock, cover, tilt, garage, heating-mode, preset and target-temperature commands are capability-aware; webhook delivery, local/offline control and representative-hardware certification remain |
| Somfy TaHoma local | 🟡 | ✅ | Official local developer mode reads the gateway setup and preserves stable device URLs, keeps a renewable event listener with bounded setup recovery, and submits only commands the gateway advertises. Reported locks, heating, shutters, blinds, curtains, gates, garage doors, alarm panels and sirens use Haven's normal state and command pipeline; stateless RTS position is not fabricated, uncommon widgets and physical gateway/device certification remain |
| Flo by Moen | 🟡 | ✅ | Native account authentication refreshes expiring provider tokens and bounded polling preserves stable location/device identity. Supported shutoff valves and leak detectors publish confirmed valve position, leak/problem state, flow, pressure, water temperature, humidity, battery, daily usage, protection mode and availability; valve changes synchronously read back confirmed state. Provider-internet dependency and representative-device certification remain |
| DoorBird | 🟡 | ✅ | Direct LAN Basic authentication reads stable device identity and only reported relays, proxies private snapshots, and reconnects the multipart doorbell/motion monitor into Haven events, history and automations. Claimed stations are forced to protected or monitor-only policy; each relay requires explicit manual confirmation. Browser microphone audio is downsampled and encoded as a bounded 8 kHz G.711 mu-law talkback clip without exposing device credentials. Live hardware testing, event-time thumbnails, continuous low-latency talkback and cloud history remain |
| Nuki Bridge | 🟡 | ✅ | Native Bridge HTTP inventory preserves stable Nuki device type/ID identities for Smart Locks, Smart Doors and Openers. Cached lock/opener state, Door Sensor contact, battery/charging, keypad low-battery and Opener ring activity flow through Haven history, automations and realtime updates. Lock/unlock, unlatch, electric-strike and ring-to-open controls are protected, serialized per bridge, and synchronously read back authoritative state. Optional secret-path callbacks reconcile immediately with bounded polling recovery; callback slots owned by other clients are preserved. Official setup discovery and physical button authorization are guided but optional, and normal operation remains local. The Bridge protocol sends its API token over LAN HTTP, so a trusted Wi-Fi network or VLAN is required. Keypad-user identity, maintenance-log import, unbridged products and physical-device certification remain. |
| Bosch Smart Home Controller | 🟡 | ✅ | Native local HTTPS uses Bosch’s controller CA plus a self-generated RSA client certificate; the system password and private key never return to the browser. mDNS/manual setup, Controller I/II button guidance, stable controller/device identities, bounded inventory, service-level partial-failure isolation, JSON-RPC long polling, proactive subscription renewal and periodic authoritative recovery are implemented. Observed services map temperature/humidity, room climate, valve position, shutters/blinds, contacts, leaks, power switching/metering, battery, alarms and Outdoor Siren state. Heating, covers, switches, water valves and intrusion arming/disarming use constrained writes with authoritative read-back; safety domains are protected and undocumented siren activation is not fabricated. Camera media/talkback, undocumented controller internals, uncommon services and physical-controller/device certification remain. |
| Tuya | 🟡 | ✅ | The official regional Tuya OpenAPI is implemented natively with HMAC-SHA256 request signing, cached expiring tokens, bounded linked-user pagination, capability-aware DP mapping and commands, hot-reloaded project setup and redacted secrets. A linked cloud project and representative hardware still require live certification; proprietary data points remain deliberately unmapped |
| Smart Life | 🟡 | ✅ | Smart Life has its own account identity and device namespace while sharing Haven's official Tuya OpenAPI transport. Linked-project inventory, common device state and controls, error handling and secret-safe setup work; it does not scrape the consumer app or promise local/offline control, and live account certification remains |
| TP-Link Kasa & Tapo | 🟡 | ✅ | Direct LAN support implements legacy XOR TCP/UDP plus authenticated KLAP v1/v2 handshakes, AES-CBC framing, response signatures and bounded requests. Local discovery covers legacy port 9999 and RSA-keyed encrypted discovery on ports 20002/20004. Haven learns a canonical hardware identity, rejects a reused address whose responding identity differs, verifies newly discovered addresses through the configured device protocol, and atomically saves confirmed DHCP migrations. Common advertised switch/light/brightness/colour/temperature/energy state and commands use Haven's normal pipeline. SMART AES firmware, devices that omit a stable discovery identity and physical-model certification remain |
| Reolink | 🟡 | ✅ | The direct local camera/NVR API caches bounded login leases, renews them before expiry and retries one rejected session without multiplying logins. Device-reported channel UIDs preserve identity across recorder slot moves; a failed NVR channel retains the other channels and reports degraded health. Snapshots, `GetEvents` reconciliation, battery, charging, floodlight, siren, exact PTZ presets and recording state remain capability-aware. Advertised ONVIF PullPoint events renew and reconnect independently of polling, while origin-locked device-reported RTSP streams use Haven's existing private camera renderer. A bounded seven-day/200-item Reolink archive search feeds responsive playback through opaque IDs, including `NvrDownload` preparation and private byte-range proxying. Matching-IP ONVIF inventory is deduplicated. Recorded-audio behavior, uncommon permission profiles and physical camera/NVR certification remain. |
| Roborock | 🟡 | ✅ | Native regional email-code login discovers account homes and vacuums, while the official encrypted MQTT V1 framing provides live battery, state, error, clean time/area and start, pause, stop, dock and locate commands. Tokens and device keys remain backend-only. Non-V1 protocols, maps, consumables, fan mode, captcha variants and real-vacuum certification remain |
| Ring | 🟡 | ✅ | Native password/verification-code OAuth stores only rotating account tokens and a hardware ID. Bounded account polling exposes doorbells, cameras, shared devices, chimes, intercoms and account-advertised alarm/security hardware with active ding/motion, contact, tamper, smoke/CO, water, battery, alarm and siren state. Retained history becomes deduplicated Haven camera events and entitled clips stream through opaque backend IDs; snapshots plus advertised light, siren, motion-detection, volume, sound-test and unlock controls remain capability-aware. The provider exposes no supported general push contract for this client boundary, so Haven uses bounded reconciliation and does not claim cloud push; WebRTC live view, complete Ring Alarm command coverage and real-account certification remain. |
| Google Nest Device Access | 🟡 | ✅ | Official OAuth onboarding stores renewable credentials locally with one-time expiring state, bounded token refresh and SDM inventory polling. Only reported traits become capabilities: connectivity, ambient temperature/humidity, thermostat mode/action, Eco mode and heat/cool setpoints. Trait-aware commands use Google's documented SDM command API. Optional Pub/Sub pull/acknowledge adds timestamp-ordered motion, person, sound and doorbell events; event images are generated on demand and streamed through Haven without exposing their short-lived token. Browser live video, displays without useful SDM traits, webhook delivery and representative-account certification remain. |
| August | 🟡 | ✅ | Official August OAuth uses one-time expiring state and locally stored renewable tokens. Bounded account polling imports stable locks, DoorSense contact state, keypads and doorbells; shared locks are read-only, owner locks expose lock/unlock, and provider activity history recovers doorbell motion/ding events. Doorbell snapshots stream through Haven without exposing content tokens. Regional account variants, PubNub/WebSocket push, live video/talkback, uncommon hardware fields and representative-account certification remain. |
| Yale Home | 🟡 | ✅ | A distinct Yale Home OAuth identity and namespace use the shared native Yale Access transport without depending on August, Home Assistant or a Python runtime. Locks, DoorSense, keypads, doorbells, battery/connectivity, permission-aware lock/unlock, retained doorbell events and protected snapshots follow Haven's normal device, camera, history and automation paths. Regional variants, push delivery, live video/talkback and physical certification remain. |
| Netatmo Connect | 🟡 | ✅ | Official OAuth with renewable backend-only tokens and configurable least-privilege scopes imports account homes, rooms, schedules, Energy modules, Security cameras/sensors, weather stations and Aircare monitors. Bounded polling maps reported heating/setpoints, boiler activity, temperature, humidity, CO₂, noise, pressure, rain, wind, air quality, opening, occupancy, smoke/CO, siren state, battery, signal, connectivity, power and energy. Reported thermostat, home-mode, floodlight, monitoring, switch and brightness controls use native APIs; sirens remain read-only because Netatmo's public OAuth API rejects that write. Camera snapshots use only provider HTTPS VPN URLs; retained and secret-path webhook camera events feed Haven's timeline with polling recovery. WebRTC/HLS live view, recording playback, broad third-party Legrand/BTicino/Bubendorff controls and representative-account certification remain. |
| ONVIF | 🟡 | ✅ | Native WS-Discovery identifies Network Video Transmitters and origin-locks every advertised service URL. WS-Security UsernameToken digest authentication protects SOAP requests; the standard Device service catalogue negotiates Media v1 or Media2 profiles, including Media2-only cameras and transparent fallback when a reported v1 service fails. Identity, H.264 profiles, microphone/speaker presence, snapshots and private RTSP-to-MJPEG live views use the selected service; advanced details show the negotiated version. Recording Control inventory and bounded Recording Search sessions merge human names, archive time coverage, status, retention and video/audio/metadata tracks; every search session is explicitly closed. The Replay service issues origin-locked RTSP URIs behind opaque public recording IDs and supervised private browser streams, with responsive play/stop controls. Active archive state feeds the common camera inventory and rich detail view. PullPoint subscriptions renew and reconnect while typed motion/input events flow through persistence, automations and realtime updates. Continuous, relative and absolute PTZ, stop and reported presets use bounded backend commands and responsive controls. The Imaging service reads each camera's authoritative brightness, contrast, colour-saturation and sharpness ranges plus IR-cut and autofocus modes, persists native changes, and republishes confirmed values as typed automation capabilities. Advertised PTZ auxiliary wiper commands use the same path. Recorded audio, download/export, talkback and physical camera certification remain |
| RESTful / RESTful Command | 🟡 | ✅ | Hot-reloaded HTTP(S) JSON resources support Basic/bearer authentication, custom headers, JSON Pointer extraction into strongly typed capabilities, bounded responses, native discovery and POST/PUT/PATCH JSON commands through the normal device command path. Arbitrary templates, XML/XPath, multipart bodies and form encoding are intentionally absent |
| Shelly | 🟡 | ✅ | Automatic local mDNS discovery feeds a live no-refresh onboarding flow for every Wi-Fi generation. Gen1 devices use bounded Basic-auth REST for identity, settings, authoritative state and relay/light/roller commands; multicast CoIoT messages are decoded by stable device identity and immediately reconcile relays, dimmers, colour temperature, rollers, inputs/button events, temperature, humidity, illuminance, flood/smoke, battery, network health and single/three-phase energy through the normal event/history/automation/realtime pipeline. Gen2+ RPC retains SHA-256 digest authentication, authenticated WebSocket status/button notifications, poll recovery and its broader component mapping. Configuration and credentials hot-reload without exposing secrets. Uncommon model-specific profiles and physical model certification remain |
| Tasmota | 🟡 | ✅ | Native local HTTP command/state support includes hot-reloaded multi-device setup, backend-only Web Admin credentials, relay channels, dimmable/colour lights, shutters, fans, system/network health, energy meters and typed temperature, humidity, pressure, air-quality, particulate, moisture, distance, weight and contact sensors. Commands synchronously refresh through the normal event/history/automation/realtime path. MQTT push remains available through Haven's existing Tasmota discovery lane; exhaustive firmware-module and physical certification remain |
| ESPHome | 🟡 | ✅ | Native API nodes connect directly over plaintext or Noise PSK encryption, discover 21 entity families, subscribe to live state, report availability, reconnect after configuration hot reload and send typed commands for switches, lights, fans, covers, climate, numbers, selects, locks, buttons, media players, alarms, text and temporal controls. Every observation follows the normal history/automation/realtime pipeline. ESPHome API services, Bluetooth proxying, voice-assistant streams and physical node certification remain |
| WLED | 🟡 | ✅ | Native local JSON and WebSocket support discovers controllers and individual LED segments, streams availability/state changes, reads effect/palette/preset catalogues and controls power, brightness, colour, effects, palettes and presets through the shared event pipeline. HTTPS polling supports configurable certificate validation; WebSocket streaming currently requires a trusted certificate, and physical controller certification remains |
| Philips Hue | 🟡 | ✅ | Native local v2 API support automatically discovers bridges over `_hue._tcp` mDNS, performs physical link-button registration, stores bridge credentials locally, groups child services into physical lights/remotes/sensors, discovers rooms, grouped lights and scenes, consumes the SSE event stream with poll recovery, and controls power, brightness, CIE colour, colour temperature and scene recall. The responsive setup flow continuously presents nearby bridges without a refresh action. Entertainment streaming and physical bridge certification remain |
| WiZ | 🟡 | ✅ | Native UDP broadcast discovery finds products by stable MAC identity with optional fixed-IP overrides. Poll reconciliation and 20-second push registration stream `syncPilot` state for lights, plugs, power monitoring, ceiling fans, remotes and SpaceSense occupancy through the normal event/automation/history/realtime pipeline; typed commands cover power, brightness, white temperature, RGB colour, scenes, fan speed, breeze mode and direction. A capability-driven lighting/airflow panel provides rich responsive controls. Dual-head zoned luminaires and physical model certification remain |
| LIFX | 🟡 | ✅ | Native LAN binary protocol support uses official tagged GetService broadcasts to find devices by stable target identity and advertised UDP port, with optional fixed-IP overrides. The bundled official product registry and firmware-aware feature upgrades provide exact model identity, avoid unsupported packet probes, and expose device firmware, Wi-Fi signal and uptime. Bounded polling maps power, brightness, hue, saturation, colour temperature and supported infrared night-vision output, and sends acknowledged power/HSBK/infrared commands with device-side transitions. Linear multizone products read every legacy or extended zone—including multi-packet devices above 82 zones—and accept strongly typed per-zone colours. Matrix products such as Tile, Candle and Ceiling read the complete device chain, panel geometry and every pixel, then write native Set64 frames. Native on-device firmware effects are fully typed and bidirectional: multizone Move includes direction, while matrix Morph, Flame and firmware-gated Ceiling Sky modes include speed, duration and palettes. Responsive editors are shared by device controls, scenes and automations. LIFX Clean HEV devices expose live sanitising state, timing, configuration, result and controls. LIFX Switch products expose independently observed and commanded local channels, with safe discovery and a hot-reloadable count override. Button-capable Switch, Dimmer, Luna, Mirror and strip products read and write native haptic duration plus on/off HSBK backlights through one typed atomic control. Everything uses the normal event/automation/history/realtime pipeline. Physical model certification remains |
| Google Cast | 🟡 | ✅ | Native mDNS discovery automatically finds local Cast receivers, then Cast V2 TLS channels expose receiver application, media title, playback, position, duration, source, volume and mute through the normal device/event/history/automation/realtime pipeline. Play, pause, stop, volume, mute and validated HTTP(S) media loading use backend commands, with rich renderer cards and capability-aware transport controls. Cast groups, queue navigation, app-specific namespaces and physical receiver certification remain |
| Apple TV | 🟡 | ✅ | Native Bonjour discovery and a supervised local Companion/AirPlay/RAOP controller import device identity, power, application, playback, track metadata, position, duration, volume and mute into Haven's normal availability/history/automation/realtime pipeline. Owner-only guided pairing keeps credentials in a private local store; generic capability-driven controls cover power, playback, navigation, seek, volume and application launch. The apartment live-verifies an Apple TV 4K (3rd generation) plus two HomePod minis: both HomePods stream state without pairing, while the Apple TV awaits completion of its on-screen PIN flow before command hardware certification. Apple Home's HomePod temperature/humidity characteristics remain inaccessible because Apple does not export its HAP controller credentials or offer multi-admin sharing for those accessories. |
| Google Translate text-to-speech | ✅ | ✅ | Opt-in hot-reloaded cloud speech supports the current Home Assistant language and dialect contract, safe regional Google domains, bounded 1,000-character synthesis, slow speech, one-hour opaque audio caching, browser preview, Cast/DLNA playback and typed unattended automation actions. A configured LAN/Tailscale public URL keeps renderer credentials unnecessary |
| Radio Browser | ✅ | ✅ | The live distributed directory supports popular stations, full-text search, top categories, languages, countries and coordinate-based nearby stations. Haven resolves the current stream, registers playback clicks, accepts only supported HTTP(S) audio codecs, and sends it through claimed Cast/DLNA renderers from a responsive TanStack-cached Radio tab |
| UPnP / IGD | 🟡 | ✅ | Automatic bounded SSDP discovery follows the OCF device architecture, validates description, control and event URLs against the responding host, and recursively reads embedded services. Random callback tokens, strict `NOTIFY` header/XML validation, bounded leases, renewal, unsubscription and origin-locked callback routing provide native GENA updates; every accepted event immediately reconciles authoritative SOAP state through the normal discovery/history/automation/realtime pipeline. Standard IGD observations cover WAN status, external address, uptime, access type, maximum link rates, bytes and packet counters. Owner-only port mapping management enumerates bounded authoritative mappings, limits new targets to private LAN IPv4 addresses, sends standard `AddPortMapping`/`DeletePortMapping` actions, records activity and updates a responsive TanStack Network surface without refresh controls. IPv6 SSDP and physical gateway certification remain |
| Xbox 360 LAN presence | 🟡 | ✅ | A persistent local listener validates Microsoft's NHED SSDP presence advertisements, tracks renewable bounded leases and explicit departure messages by stable console UUID, and exposes claimable console activity, dashboard version, availability, history and automation state. Matching UniFi clients add connection and switch placement. Packet parsing and lease recovery are software-tested; physical console certification and exact foreground-title telemetry remain |
| DLNA Digital Media Renderer | 🟡 | ✅ | MediaRenderer devices found by the native UPnP controller expose AVTransport and RenderingControl state for playback, position, duration, source, volume and mute. The backend reads ConnectionManager sink protocol information, chooses the most specific compatible HTTP(S) resource, authors bounded escaped DIDL-Lite metadata, sends `SetAVTransportURI` followed by `Play`, and immediately reconciles authoritative state through history, automations and realtime. Haven also reads each renderer's SCPD action catalogue: renderers advertising `PrepareForConnection` receive a complete connection lifecycle, transport and rendering commands use the allocated instance IDs, one connection is owned per renderer, and replacement, failure or stop closes it with `ConnectionComplete`. Native GENA callbacks keep assigned renderers and dedicated tactile controls current. Physical renderer certification remains |
| DLNA Digital Media Server | 🟡 | ✅ | ContentDirectory servers found by native SSDP expose bounded `BrowseDirectChildren` navigation and authoritative `BrowseMetadata` playback resolution with decoded DIDL-Lite containers, audio, video, images, creators, artists, albums, artwork and typed multi-format resources. Haven reads each server's advertised search/sort capabilities, authors bounded escaped title/artist/album `Search` criteria, applies native title ordering and keeps every search in a dedicated TanStack query key. A responsive Network library provides capability-aware search/sort controls, cached folder queries and breadcrumbs; the server—not the browser—negotiates selected items with a claimed renderer. Write operations, server-side transcoding and physical server certification remain |
| Sonos | 🟡 | ✅ | Native local SSDP discovery identifies players without a bridge or cloud account, reads authoritative topology and bonded satellites, and publishes availability, playback, track metadata, progress, group/coordinator state, queue size, volume, mute, bass, treble, loudness, night sound, speech enhancement, play mode and crossfade through the normal history/automation/realtime pipeline. Random callback tokens, strict notification validation, bounded renewable leases and isolated cleanup provide immediate native LAN event reconciliation with poll recovery. Backend commands cover transport, seek, sound, room joining/separation, queue browse/add/play/remove/clear, favourites with private artwork proxying, and persistent speaker alarm create/edit/enable/delete. The responsive Media surface uses dedicated TanStack hooks for whole-home groups, per-player controls, queues, favourites and alarms. Home-theatre bond authoring, music-service account setup and physical-player certification remain |
| Network UPS Tools (NUT) | ✅ | ✅ | Native bounded upsd TCP sessions authenticate each operation and map UPS status, mains/battery/problem flags, charge, runtime, load, real/apparent power, voltage, current, frequency and temperature into typed discovery, state, history, realtime and automations. Haven discovers each UPS's supported instant-command catalogue and provides a rich operations panel for battery tests, beeper, load, outlet and guarded shutdown actions; commands synchronously refresh device state |
| SNMP | ✅ | ✅ | Native SNMPv1/v2c/v3 sessions support MD5 and the SHA family plus DES/3DES/AES privacy, bounded scalar GET and MAC-table walks, numeric transforms, explicit boolean and enum mappings, and the complete RFC1902 SET wire-type surface. Each configured agent and presence target becomes a protocol-independent device with availability, history, automations and realtime state. Owner Settings provides a responsive hot-reload editor while community strings and security keys never return to the browser; a real local UDP agent acceptance test proves reads, presence walks and writes |
| Moon | ✅ | ✅ | A location-independent local lunar calendar publishes the same eight enum phases as Home Assistant, with hot-reloaded polling, native discovery, realtime state and automation conditions. No cloud service is involved |
| Sun | ✅ | ✅ | High-accuracy local NREL solar positioning publishes horizon state, elevation, azimuth, rising direction, civil dawn/dusk, sunrise/sunset, solar noon and solar midnight as typed capabilities. Household coordinates hot-reload, every observation follows the history/automation/realtime pipeline, and the Planner has a responsive daylight surface; no cloud service is involved |
| Uptime | ✅ | ✅ | Publishes Haven's exact UTC process-start timestamp as a typed timestamp sensor; it is distinct from the host uptime duration exposed by System Monitor |
| Local IP Address | ✅ | ✅ | Resolves the operating system's currently selected outbound route and publishes its LAN address locally without contacting a cloud API |
| CPU Speed | ✅ | ✅ | Samples current per-core frequency, averages it in GHz and preserves CPU brand metadata through native discovery |
| Season | ✅ | ✅ | Supports both meteorological and astronomical boundaries, swaps seasons by configured home hemisphere and exposes the same spring/summer/autumn/winter enum contract |
| Version | ✅ | ✅ | Publishes the running Haven backend version through typed discovery, state, realtime and automation inputs |
| Worldclock | ✅ | ✅ | Hot-reloaded clocks accept validated IANA timezones and configurable time formats; each clock is an independently claimable typed device |
| Input boolean | ✅ | ✅ | UI-created persisted toggles restore with the home snapshot and use typed commands, realtime updates, scenes and automations |
| Input number | ✅ | ✅ | UI-created persisted numeric helpers enforce finite minimum, maximum and step constraints plus optional unit metadata in both frontend and backend |
| Input datetime | ✅ | ✅ | UI-created date-only, time-only and combined datetime helpers validate their configured shape and expose native browser controls |
| Input select | ✅ | ✅ | UI-created persisted choices enforce a bounded unique option set and flow through commands, scenes and automations |
| Input text | ✅ | ✅ | UI-created persisted text supports minimum/maximum lengths, bounded regular-expression validation and password-style presentation |
| Input button | ✅ | ✅ | Every press emits a typed button event even when consecutive values match, allowing reliable repeated automation triggers |
| Counter | ✅ | ✅ | Persisted bounded values use native controls, commands, scenes and automations |
| Threshold | ✅ | ✅ | Above, below and in-range evaluation follows every numeric source event |
| Min/Max | ✅ | ✅ | Multi-source min, max, mean, median, sum and range helpers recalculate live |
| Derivative | ✅ | ✅ | Rolling timestamp-aware rates use real observation history |
| Integral | ✅ | ✅ | Trapezoidal integration supports seconds, minutes, hours and days |
| Statistics | ✅ | ✅ | Rolling mean, median, extrema, sum, range, change, count and standard deviation |
| Filter | ✅ | ✅ | Configurable rolling means smooth noisy numeric sources |
| Trend | ✅ | ✅ | Rolling slopes become automation-ready rising/falling boolean state |
| Group | ✅ | ✅ | Explicit any/all semantics combine boolean capabilities through the event pipeline |
| Mold Indicator | ✅ | ✅ | Indoor temperature/humidity and outdoor temperature produce bounded local risk percentages |
| Compensation | ✅ | ✅ | Finite polynomial coefficients safely correct numeric sources |
| Bayesian | ✅ | ✅ | Weighted observations produce configurable probability-threshold binary state |
| Proximity | ✅ | ✅ | The nearest absolute value across configured numeric sources updates live |
| Utility Meter | ✅ | ✅ | Positive deltas from cumulative totals persist into history, energy and automations |
| History Stats | ✅ | ✅ | Active time, activation count and active ratio use persisted observations |
| Template | ✅ | ✅ | Structured numeric aggregations and boolean any/all replace arbitrary executable templates |
| Times of the Day | ✅ | ✅ | IANA-timezone ranges, including midnight crossings, publish live binary state |
| Workday | ✅ | ✅ | Local weekdays and explicit date exclusions run without a cloud calendar |
| Holiday | ✅ | ✅ | Validated local holiday dates publish timezone-aware state |
| Random | ✅ | ✅ | Bounded finite values refresh locally each minute through history and realtime |
| Generic Thermostat | ✅ | ✅ | Writable targets and two-sided hysteresis command real boolean actuators through their adapters |
| Generic Hygrostat | ✅ | ✅ | Writable humidity targets and two-sided hysteresis command real boolean actuators |
| Timer | ✅ | ✅ | Persisted active/paused/idle countdowns resume from platform checkpoints |
| Alert | ✅ | ✅ | Boolean activation creates one-shot internal and configured external notifications |
| Discord | 🟡 | ✅ | Outbound-only webhook delivery preserves rich title and priority colour without allowing alert content to mention channel members |
| Slack | 🟡 | ✅ | Outbound-only incoming webhooks receive header/section blocks plus a title-and-priority fallback |
| Telegram Bot | 🟡 | ✅ | Outbound-only bot messages preserve title and priority; low-priority alerts use Telegram's silent-delivery flag |
| Pushover | 🟡 | ✅ | Outbound-only delivery maps native title, priority, sound, TTL and acknowledged critical-retry fields from Haven's rich alert |
| Pushbullet | 🟡 | ✅ | Outbound-only note pushes preserve title and render priority explicitly |
| ntfy | 🟡 | ✅ | Outbound-only public, bearer-authenticated and self-hosted topics receive native title, priority and severity tags |
| Apprise | 🟡 | ✅ | Outbound-only delivery maps rich title/body and info, warning or failure type through the configured Apprise route |
| Mailgun | 🟡 | ✅ | Outbound-only email subject carries title and priority while the body carries the alert message |
| SendGrid | 🟡 | ✅ | Outbound-only email subject carries title and priority while the body carries the alert message |
| Twilio SMS | 🟡 | ✅ | Outbound-only text SMS deliberately degrades rich alerts to an explicit priority, title and message |
| ClickSend | 🟡 | ✅ | Outbound-only text SMS deliberately degrades rich alerts to an explicit priority, title and message |
| Simplepush | 🟡 | ✅ | Outbound-only pushes preserve title and render priority explicitly |
| Pushsafer | 🟡 | ✅ | Outbound-only delivery maps native title, priority, sound, lifetime and critical retry/expiry fields |
| Signal Messenger | 🟡 | ✅ | Outbound-only Signal delivery preserves explicit priority, title and message through a local gateway |
| Matrix | 🟡 | ✅ | Outbound-only unique-transaction room messages preserve explicit priority, title and message |
| Mastodon | 🟡 | ✅ | Outbound-only statuses preserve explicit priority, title and message |
| Prowl | 🟡 | ✅ | Outbound-only delivery maps native application/event title and priority fields |
| Joaoapps Join | 🟡 | ✅ | Outbound-only pushes preserve rich title, priority and message |

### Recipe-ready provider polling catalogue

The rows below are 🔧 recipe-ready building blocks, not supported integrations. The checkmark in the “Request/parser” column means only that Haven has a bounded generic request and parser for the narrow coverage described. Provider-native setup, discovery, authentication flows, commands, realtime behaviour and boundary verification remain required for promotion.

| Recipe | Request/parser | Home Assistant | Current recipe coverage |
| --- | --- | --- | --- |
| Sonarr | ✅ | ✅ | Direct v3 API polling publishes connectivity, version and branch through the device/state pipeline |
| Radarr | ✅ | ✅ | Direct v3 API polling publishes connectivity, version and branch through the device/state pipeline |
| Lidarr | ✅ | ✅ | Direct v3 API polling publishes connectivity, version and branch through the device/state pipeline |
| SABnzbd | ✅ | ✅ | Direct API polling publishes queue status, item count and download rate |
| Tautulli | ✅ | ✅ | Direct API polling publishes active stream count and total bandwidth |
| OctoPrint | ✅ | ✅ | Direct API polling publishes server and API versions with authenticated health |
| Immich | ✅ | ✅ | Direct API polling publishes server version and authenticated connectivity |
| Nextcloud | ✅ | ✅ | Direct local status polling publishes version, connectivity and maintenance state |
| Proxmox VE | ✅ | ✅ | Direct API-token polling publishes platform version and release state |
| Portainer | ✅ | ✅ | Direct local API polling publishes instance connectivity and version with optional API-key auth |
| Glances | ✅ | ✅ | Direct v4 API polling publishes host identity, uptime, CPU and memory use |
| Pi-hole | ✅ | ✅ | Direct API polling publishes filtering status, DNS query count and blocked percentage |
| AdGuard Home | ✅ | ✅ | Direct authenticated API polling publishes DNS request and blocked-query totals |
| GitLab CI | ✅ | ✅ | Direct project API polling publishes identity, open issues and last activity with optional token auth |
| Uptime Kuma | ✅ | ✅ | Direct Prometheus polling publishes monitor totals and problem state |
| Emby | ✅ | ✅ | Direct local API polling publishes media-server identity, version and connectivity |
| Seerr | ✅ | ✅ | Direct API-key polling publishes request-server version and connectivity |
| Ombi | ✅ | ✅ | Direct API-key polling publishes request-server version and connectivity |
| Paperless-ngx | ✅ | ✅ | Direct token-authenticated API polling publishes document totals and connectivity |
| Volumio | ✅ | ✅ | Direct local API polling publishes music-server version and connectivity |
| OwnTone | ✅ | ✅ | Direct local API polling publishes library identity, version and connectivity |
| Plex Media Server | ✅ | ✅ | Direct token-authenticated identity polling publishes claimed state and server version |
| UptimeRobot | ✅ | ✅ | Direct authenticated API polling publishes account monitor capacity and connectivity |
| Prometheus | ✅ | ✅ | Direct API polling publishes build version, revision and connectivity |
| InfluxDB | ✅ | ✅ | Direct health polling publishes database status and version with optional token auth |
| Sentry | ✅ | ✅ | Direct bearer-authenticated API polling publishes service version and connectivity |
| Cloudflare | ✅ | ✅ | Direct bearer-authenticated token verification publishes status and problem state |
| Tailscale | ✅ | ✅ | Direct API polling publishes tailnet device count and connectivity |
| OPNsense | ✅ | ✅ | Direct local API-key authentication publishes firewall status and connectivity |
| Syncthing | ✅ | ✅ | Direct API-key polling publishes node identity, uptime and connectivity |
| qBittorrent | ✅ | ✅ | Native Web API login retains its session and publishes application version and connectivity |
| OpenWeatherMap | ✅ | ✅ | Direct API-key polling publishes temperature, humidity, pressure and wind state |
| AccuWeather | ✅ | ✅ | Direct API-key polling publishes metric temperature, humidity, pressure and wind state |
| Tomorrow.io | ✅ | ✅ | Direct API-key polling publishes realtime temperature, humidity, pressure and wind state |
| WeatherFlow | ✅ | ✅ | Direct token-authenticated observation polling publishes station climate and wind state |
| National Weather Service | ✅ | ✅ | Direct NWS observation polling publishes climate and wind state with the required client identity |
| Buienradar | ✅ | ✅ | Direct station-feed polling publishes temperature, humidity, pressure and wind state |
| Météo-France | ✅ | ✅ | Direct bearer-authenticated polling projects climate values into typed state |
| AEMET OpenData | ✅ | ✅ | Direct API-key polling projects climate values into typed state |
| SMHI | ✅ | ✅ | Direct public-endpoint polling projects climate values into typed state |
| IPMA | ✅ | ✅ | Direct public-endpoint polling projects climate values into typed state |
| World Air Quality Index | ✅ | ✅ | Direct token-authenticated polling publishes AQI, PM2.5 and PM10 state |
| AirNow | ✅ | ✅ | Direct API-key polling publishes official AQI state |
| OpenUV | ✅ | ✅ | Direct token-authenticated polling publishes UV-index state |
| Forecast.Solar | ✅ | ✅ | Direct forecast polling publishes expected solar power and energy state |
| Bitcoin | ✅ | ✅ | Direct price-feed polling publishes typed monetary state |
| Coinbase | ✅ | ✅ | Direct exchange-rate polling publishes typed monetary state |
| Open Exchange Rates | ✅ | ✅ | Direct API-key polling publishes typed currency-rate state |
| Alpha Vantage | ✅ | ✅ | Direct API-key polling publishes typed market-price state |
| Etherscan | ✅ | ✅ | Direct API-key polling publishes typed account-value state |
| Kraken | ✅ | ✅ | Direct public ticker polling publishes typed market-price state |
| Steam | ✅ | ✅ | Direct API polling publishes current game player counts |
| Last.fm | ✅ | ✅ | Direct API-key polling publishes recent-track identity and totals |
| Twitch | ✅ | ✅ | Direct OAuth polling publishes matching stream totals |
| YouTube | ✅ | ✅ | Direct API-key polling publishes matching resource totals |
| Discogs | ✅ | ✅ | Direct token-authenticated polling publishes collection/search totals |
| Reddit | ✅ | ✅ | Direct OAuth polling publishes listing totals |
| Lichess | ✅ | ✅ | Direct API polling publishes active game totals with optional authentication |
| Chess.com | ✅ | ✅ | Direct public API polling publishes player identity and ID |
| International Space Station | ✅ | ✅ | Direct public API polling publishes people/timestamp observations |
| OpenSky Network | ✅ | ✅ | Direct public or authenticated API polling publishes aircraft totals |
| HomeWizard | ✅ | ✅ | Direct local API polling publishes typed power, energy, gas and water observations |
| Ecowitt | ✅ | ✅ | Direct authenticated API polling publishes typed weather-station observations |
| AirGradient | ✅ | ✅ | Direct local API polling publishes typed climate and air-quality observations |
| Airthings | ✅ | ✅ | Direct bearer-authenticated polling publishes typed air-quality observations |
| PurpleAir | ✅ | ✅ | Direct API-key polling publishes typed particulate and air-quality observations |
| Ambient Weather Station | ✅ | ✅ | Direct authenticated API polling publishes typed weather-station observations |
| Sensor.Community | ✅ | ✅ | Direct public API polling publishes typed particulate and climate observations |
| AirVisual Pro | ✅ | ✅ | Direct local API polling publishes typed air-quality and climate observations |
| Awair | ✅ | ✅ | Direct bearer-authenticated polling publishes typed air-quality observations |
| Airly | ✅ | ✅ | Direct API-key polling publishes typed air-quality observations |
| Electricity Maps | ✅ | ✅ | Direct token-authenticated polling publishes typed carbon-intensity state |
| Open Energy Australian tariff service | 🟡 | N/A | Direct public API polling maps flat and seasonal time-of-use DNSP import prices and daily network charges into Haven's tariff timeline using the configured Australian timezone. Rates exclude GST and retailer charges; demand pricing and export credits remain intentionally unpriced rather than being presented as complete household costs |
| Red Eléctrica ESIOS PVPC | 🟡 | N/A | Direct public archive polling maps Spain's hourly regulated PVPC active-energy prices for Península/Baleares/Canarias or Ceuta/Melilla into Haven's tariff timeline, including 23/25-hour clock-change days. Contracted-power charges, meter rental and taxes remain explicitly excluded |
| Tibber | ✅ | ✅ | Direct GraphQL polling publishes typed live energy-price state |
| Sense | ✅ | ✅ | Direct bearer-authenticated polling publishes typed power and energy state |
| Smappee | ✅ | ✅ | Direct bearer-authenticated polling publishes typed power and energy state |
| Flume | ✅ | ✅ | Direct authenticated polling publishes typed water and flow state |
| Dropbox | ✅ | ✅ | Direct bearer-authenticated API polling publishes account and storage state |
| OneDrive | ✅ | ✅ | Direct Microsoft Graph polling publishes drive identity and storage state |
| OneDrive for Business | ✅ | ✅ | Direct Microsoft Graph polling publishes business-drive identity and storage state |
| Google Drive | ✅ | ✅ | Direct OAuth API polling publishes drive identity and storage state |
| Google Sheets | ✅ | ✅ | Direct OAuth API polling publishes sheet identity and result state |
| Google Tasks | ✅ | ✅ | Direct OAuth API polling publishes task-list identity and totals |
| Todoist | ✅ | ✅ | Direct bearer-authenticated polling publishes task identity and totals |
| Mealie | ✅ | ✅ | Direct bearer-authenticated polling publishes recipe and meal-plan state |
| Tractive | ✅ | ✅ | Direct bearer-authenticated polling publishes tracker battery and distance state |
| Notion | ✅ | ✅ | Direct versioned API polling publishes database/page identity and totals |
| Google Mail | ✅ | ✅ | Direct OAuth API polling publishes mailbox identity and message totals |
| Fitbit | ✅ | ✅ | Direct OAuth API polling publishes typed health and activity observations |
| Withings | ✅ | ✅ | Direct OAuth API polling publishes typed health observations |
| Dexcom | ✅ | ✅ | Direct OAuth API polling publishes typed glucose observations |
| Monzo | ✅ | ✅ | Direct OAuth API polling publishes typed account-balance state |
| Starling Bank | ✅ | ✅ | Direct OAuth API polling publishes typed account-balance state |
| NextDNS | ✅ | ✅ | Direct API-key polling publishes profile identity and query totals |
| Duck DNS | ✅ | ✅ | Direct token-authenticated polling publishes dynamic-DNS result state |
| Waze Travel Time | ✅ | ✅ | Direct route polling publishes typed duration and distance state |
| Google Maps Travel Time | ✅ | ✅ | Direct API-key route polling publishes typed duration, delay and distance state |
| HERE Travel Time | ✅ | ✅ | Direct API-key route polling publishes typed duration, delay and distance state |
| Swiss public transport | ✅ | ✅ | Direct public API polling publishes typed departure state |
| Nederlandse Spoorwegen | ✅ | ✅ | Direct subscription-key polling publishes typed departure state |
| Entur | ✅ | ✅ | Direct public API polling publishes typed departure state |
| Transport NSW | ✅ | ✅ | Direct API-key polling publishes typed departure state |
| UK Transport | ✅ | ✅ | Direct API-key polling publishes typed departure state |
| London Underground | ✅ | ✅ | Direct public API polling publishes typed arrival and disruption state |
| MTA New York City Transit | ✅ | ✅ | Direct API-key polling publishes typed arrival state |
| Rejseplanen | ✅ | ✅ | Direct access-ID polling publishes typed departure state |
| Västtrafik | ✅ | ✅ | Direct bearer-authenticated polling publishes typed departure state |
| RMV | ✅ | ✅ | Direct access-ID polling publishes typed departure state |
| De Lijn | ✅ | ✅ | Direct subscription-key polling publishes typed departure state |
| NMBS | ✅ | ✅ | Direct public API polling publishes typed departure state |
| Irish Rail Transport | ✅ | ✅ | Direct public API polling publishes typed departure state |
| CityBikes | ✅ | ✅ | Direct public API polling publishes typed bike-availability state |
| Enphase Envoy | ✅ | ✅ | Direct authenticated polling publishes typed solar, grid and storage state |
| Fronius | ✅ | ✅ | Direct local API polling publishes typed inverter power and energy state |
| SolarEdge | ✅ | ✅ | Direct API-key polling publishes typed solar power and energy state |
| SMA Solar | ✅ | ✅ | Direct local API polling publishes typed inverter power and energy state |
| Growatt | ✅ | ✅ | Direct bearer-authenticated polling publishes typed solar and storage state |
| Tesla Powerwall | ✅ | ✅ | Direct token-authenticated local polling publishes typed solar, grid and battery state |
| Tesla Wall Connector | ✅ | ✅ | Direct local API polling publishes typed charging power and energy state |
| Wallbox | ✅ | ✅ | Direct bearer-authenticated polling publishes typed charger power and energy state |
| Victron GX | ✅ | ✅ | Direct bearer-authenticated polling publishes typed solar, battery and grid state |
| Homevolt | ✅ | ✅ | Direct bearer-authenticated polling publishes typed battery, grid and energy state |
| SolaX Power | ✅ | ✅ | Direct token-header polling publishes typed inverter power and energy state |
| Kostal Plenticore | ✅ | ✅ | Direct bearer-authenticated polling publishes typed inverter and battery state |
| APsystems | ✅ | ✅ | Direct bearer-authenticated polling publishes typed inverter power and energy state |
| PVOutput | ✅ | ✅ | Direct API/system-key polling publishes typed solar generation state |
| IoTaWatt | ✅ | ✅ | Direct local API polling publishes typed circuit power and energy state |
| Emoncms | ✅ | ✅ | Direct API-key polling publishes typed power and energy feed state |
| YouLess | ✅ | ✅ | Direct local API polling publishes typed power and energy state |

### Native device and provider integrations

| Integration | Haven | Home Assistant | Haven status |
| --- | --- | --- | --- |
| BTHome v2 unencrypted advertisements | ✅ | ✅ | Full current sensor/binary object table and room onboarding |
| USGS Earthquakes | ✅ | ✅ | Dedicated keyless setup polls the official bounded past-day GeoJSON feed every minute, filters non-earthquake events, and publishes connectivity, generated time, earthquake count, strongest and latest magnitude/location, latest coordinates/depth, alert level and tsunami flag through native discovery, history and automations. Typed parser and real HTTP exchange tests cover the provider boundary; live USGS and Haven runtime verification is recorded with the implementation |
| GDACS | ✅ | ✅ | Dedicated keyless setup polls the official current-events GeoJSON API on its six-minute update cadence. A green/orange/red threshold filters active earthquakes, tropical cyclones, floods, volcanoes, wildfires and droughts; per-hazard and per-level totals plus the highest-priority alert's identity, country, severity, timestamps and coordinates flow through native discovery, history and automations. Provider-schema, filtering and real HTTP exchange tests cover the boundary, with source attribution retained on the Haven device |
| GitHub repository monitoring | ✅ | ✅ | Dedicated setup monitors one public or private repository through GitHub's official REST API. Public repositories need no credential; an optional fine-grained token is stored only in Haven's private config and never returned by the settings API. Connectivity, visibility, default branch, open issue/pull-request count, stars, forks, subscribers, size, private/archive/disabled/problem state, language, licence, push time and update time flow through native discovery, history and automations as deliberately read-only state. Typed provider-schema and real HTTP exchange tests cover the bounded adapter contract |
| Transport for London | ✅ | ✅ | Dedicated setup polls all 20 current Underground, DLR, Elizabeth line, Overground and Tram services through TfL's Unified API, with an optional application key that is never returned by Haven. Line status, disruption reasons and deduplicated vehicles are combined with official route sequences; the World map draws the ordered stop-to-stop lines while reported locations and arrival predictions drive directional, continuously interpolated train estimates. Compact line-coloured station symbols open live arrival boards with line, destination, platform, due-time and expected-time details. Animation updates are isolated and paused during gestures, and all TfL detail is hidden at global zoom levels. The integration remains a read-only home service and includes OpenFreeMap, OpenMapTiles, OpenStreetMap, and TfL attribution. Typed provider parsing, interpolation and live HTTP verification cover the boundary |
| Eurostar and SNCF live rail | ✅ | ✅ | Independent Settings toggles ingest the providers' official keyless GTFS schedules and GTFS-Realtime delay feeds through one bounded, native Rust adapter. World draws only active trip paths and timetable-estimated trains at useful zoom levels; denser SNCF content appears later than Eurostar, markers disappear during gestures, and station popups show upcoming trains and published platforms. Provider data is read-only, hot-reloaded and directly attributed. |
| National Rail Darwin | ⏳ | 🟡 | Rail Data Marketplace registration is complete, but live departure boards still require the account's generated consumer key and selected station CRS codes. No credential or station scope is assumed or committed. |
| BTHome encryption | ✅ | ✅ | Hot-reloaded per-device keys, AES-CCM authentication, counter replay protection and plaintext downgrade rejection |
| Active BLE devices | 🟡 | ✅ | Explicit hot-reloaded GATT device sessions connect/reconnect locally, auto-map standard Environmental Sensing and Battery characteristics, consume notifications, poll as a fallback, and support configurable typed read/write codecs. Real-device profile verification and the proprietary-device catalogue remain |
| Remote Bluetooth proxies | 🟡 | ✅ | Authenticated hot-reloadable adapter event/command transport works; packaged remote BLE scanner pending |
| MQTT | 🟡 | ✅ | Live Mosquitto round trip verifies hot-reloaded broker sessions, Home Assistant discovery/config, base-topic expansion, explicit availability, state ingestion and commands for typed sensor/binary classes, buttons and compound devices. Vacuum activity/actions/fan speed/segment jobs and lawn-mower activity/per-action topics have contract tests; arbitrary Jinja templates and live cleaner hardware verification remain |
| UniFi Network PoE | ✅ | ✅ | Verified against the local console: active PoE ports feed device/room energy as internal loads, reconcile client names, and never appear as fake devices. The isolated `poe_power` response is undocumented and therefore version-sensitive |
| UniFi Protect | 🟡 | ✅ | Verified against the local console: discovers real cameras, reconciles Network client/switch/PoE identity, reports separate live-view/event/management diagnostics, serves private live JPEG previews, persists an event timeline, proxies retained thumbnails/clips and exposes typed camera-event automation triggers. Owner-only recording/motion controls use the local controller, preserve smart zones and disable themselves after an explicit permission denial. Talkback remains. The dedicated account currently lacks Protect management permission, so Haven identifies that exact limitation without hiding the working live features |
| Jellyfin | ✅ | ✅ | Verified against a real Jellyfin 10.11 server: hot-reloaded API-key configuration, server/session and library polling, search, metadata/progress/artwork, realtime UI, playback controls, play-to-player and playing/paused/stopped automation triggers all work through the local API. Haven also installs sunset-aware movie routines that restore the exact pre-playback light state and can pause for a Protect person detection; compare Home Assistant’s [Jellyfin integration](https://www.home-assistant.io/integrations/jellyfin/) |
| Zigbee2MQTT | 🟡 | ✅ through MQTT | Sensors, binary sensors, covers, locks, climate targets/modes, fan speed/oscillation/direction, target humidity, valves, light colour/effects and button events have bidirectional typed mappings; live-broker hardware verification pending |
| Native Zigbee coordinator | 🟡 | ✅ through ZHA | Guided Settings setup for TCP/serial radios; direct EFR32 ASHv2/EZSP transport, owner-confirmed encrypted network formation, atomic checksummed backup before formation, owner-only export and confirmed restore, safe resume-by-default startup, hot-reload reconnect, bounded pairing, endpoint and Basic identity interview, cluster binding, standard attribute-report configuration and typed reports, On/Off, Level and color-temperature commands, validated bounded OTA offers/cancellation, an isolated Aqara/IKEA/Sonoff quirk registry, realtime onboarding and suggested automations are software-tested. Exporting a network formed outside Haven is blocked by the current driver; the long tail of model quirks and real-radio/OTA verification remain |
| Matter | 🟡 | ✅ | Guided Settings setup keeps attestation and provisioning credentials local; a reproducible trust sync validates the official production PAA and Certification Declaration signing stores at an immutable upstream commit. The native in-process controller persists a stable fabric, automatically discovers bounded and expiring `_matterc._udp` commissioning windows, commissions QR/manual codes over IP or BLE, supports multi-admin, wildcard-discovers attributes, maintains live subscriptions with availability heartbeats, reads human Basic Information identity, and projects standard climate, lighting, lock, battery, air-quality, flow, instantaneous electrical and cumulative imported/exported energy state/commands into Haven capabilities. An IKEA GRILLPLATS Plug is commissioned alongside Apple Home on the apartment Thread network with production attestation; restart recovery, identity, switch state, bidirectional hardware commands, voltage, current, power, frequency and cumulative energy are hardware-verified. Broader product-family certification remains |
| Thread | ✅ | ✅ | Native bounded `_meshcop._udp` discovery automatically inventories standards-compliant border agents and publishes topology and health through the realtime API. It parses vendor/model, network identity, extended PAN ID, Thread/protocol versions, host, address and port, with hot-reloadable scan settings. The apartment verifies three Apple border-router advertisements on `MyHome632578172` and a GRILLPLATS Matter plug operating through that mesh. Apple does not export its operational dataset, so Apple-owned devices use Matter multi-admin/IP commissioning; Haven can provision a separately configured validated dataset over BLE when it owns the Thread credentials. |
| Z-Wave | 🟡 | ✅ | Haven supervises its bundled Z-Wave JS radio driver directly—no MQTT broker or separately managed controller UI. Owner-only Settings supports S2/S0 key generation, secure classic inclusion with DSK confirmation, SmartStart, exclusion, interviewed node/value ingestion, typed sensor/light/switch/fan/lock/cover/climate/meter mappings, commands, ping, network healing and checksummed atomic NVM backup/export/restore. The controller restarts on hot-reloaded configuration and rejoins the normal event/history/automation pipeline. Software and contract tests pass; a region-correct UK/EU radio and devices are still required for physical certification. |
| HomeKit Controller | 🟡 | ✅ | Native in-process HAP controller discovers and pairs HomeKit-over-IP and HomeKit-over-Bluetooth accessories, persists encrypted pairing material, reconnects after restart, imports typed sensor/light/fan/cover/lock/climate capabilities, subscribes to changes and sends commands without Homebridge. Connection, event-stream, heartbeat, recovery and hot-reload transitions persist through the shared device-availability and realtime pipeline. Two paired `HomePodSensor` advertisements are visible in the apartment lounge; Apple documents temperature and humidity on [HomePod mini and HomePod (2nd generation)](https://support.apple.com/en-ie/guide/homepod/apd8085c1032/homepod), but Apple Home does not expose its HAP controller keys or a Matter-style multi-admin sharing flow. Haven therefore cannot import those already-paired characteristics without removing/resetting the HomePods, which it will not do. An unpaired HAP accessory is still required for physical controller certification. The implementation uses the controller-side [`hap-controller`](https://docs.rs/hap-controller/latest/hap_controller/) API. |
| Vendor/cloud integrations | 🟡 | ✅, extensive | Bidirectional authenticated adapter API is stable; individual vendor drivers remain a catalogue programme |

Native Zigbee exposes live reconnect/report/command diagnostics and includes a 24-hour acceptance runner in [`docs/ZIGBEE_SOAK.md`](docs/ZIGBEE_SOAK.md). No compatible radio is currently visible in this installation, so the hardware result remains deliberately unclaimed.

Read-only provider polling and outbound-only notification delivery are useful
building blocks, but the compatibility catalogue marks them `Partial`. They do not
become `Supported` until provider-native setup, discovery, realtime behavior and
applicable commands are implemented and verified. This rule also applies when a
generic transport can already reach the service.

### Native API recipe catalogue

Haven compiles HTTP adapter recipes from `backend/src/integration_recipes.json`.
Most catalogue entries are **recipe-ready, not fully supported integrations**. A
generic recipe provides a hot-reloaded connection to the normal typed event
pipeline, but a provider name alone does not implement that provider's discovery,
OAuth or login flow, exact endpoints and schemas, commands, realtime subscription,
vendor behavior, or hardware verification. The compatibility site therefore shows
these entries as `Recipe-ready`, never `Supported`.

An entry may move from `Recipe-ready` to `Partial` or `Supported` only when its
provider-specific transport and schema are implemented, its advertised commands
work through the event pipeline, and focused contract tests exist. `Supported`
additionally requires end-to-end verification at the boundary described by the
entry. Generic auto-mapping can never satisfy that promotion rule by itself.

The shared recipe engine rejects duplicate/invalid domains, bounds responses to 1 MiB,
caps automatic fields, deduplicates capability kinds and exercises every compiled
request in Rust tests. Stateful authentication remains a dedicated implementation;
for example, Transmission handles and retries its required session-ID challenge.
Provider-specific recipes can also declare bounded typed commands. Transmission
currently exposes tested start-all, pause-all and reannounce-all commands through
the current JSON-RPC 2.0 API and the same backend capability command and activity
pipeline; it remains `Partial`
until torrent discovery, per-torrent controls, setup and real-daemon verification
are complete.
The same catalogue also contains explicit JSON-RPC requests and typed fields for
Kodi, NZBGet and Lyrion/Squeezebox, plus local camera-server health for motionEye
and Agent DVR. Cloud recipe targets use their complete provider resource URL so
location, account and device identifiers stay in hot-reloaded local config.

Push recipes expose an authenticated per-target webhook instead of being polled.
Incoming JSON is bounded before parsing, authenticated with a hot-reloaded secret,
mapped to protocol-neutral capabilities, persisted, evaluated by automations and
broadcast to the frontend through the normal realtime path.

Home Assistant’s own [Matter documentation](https://www.home-assistant.io/integrations/matter/) uses a separate Matter controller service, while its [ZHA integration](https://www.home-assistant.io/integrations/zha/) builds on zigpy and device-specific quirks. Haven keeps the Matter controller in the Rust service through the audited crate boundary while preserving its own protocol-neutral device model.

## Platform features

| Feature | Haven | Home Assistant | Gap |
| --- | --- | --- | --- |
| Homes, areas, rooms, devices, capabilities | ✅ | ✅ | Persisted areas, room assignment, device renaming and protocol-independent control policies share the validated management UI/API. Monitor-only devices retain telemetry while rejecting every command; protected devices reject scenes and automations and require an owner-confirmed manual command |
| Current state/event bus/realtime API | ✅ | ✅ | Commands, native/MQTT observations, automation evaluation, explicit integration availability plus expiry/recovery and frontend updates share one pipeline |
| Generated API contract | ✅ | N/A | Core TypeScript DTOs are generated from Rust during backend tests and consumed directly by the frontend |
| PostgreSQL persistence and restart snapshots | ✅ | ✅ | Fresh-container migrations and live startup are verified; home state, rules, runs, notifications, activity, household context, in-flight scene restore points and pending automation actions/deadlines are checkpointed and restored |
| Raw and aggregated history ranges | ✅ | ✅ | PostgreSQL serves bounded 5-minute/30-minute/2-hour/daily buckets; resilient memory mode applies the same aggregation |
| Energy management | ✅ | ✅ | Typed grid/solar/battery/load roles, explicit virtual meters, imports/exports, storage state, self-sufficiency and live device/room breakdowns share the event and history pipeline. Daily kWh is derived from persisted total-increasing counter deltas, including midnight baselines and meter resets, rather than mislabelling a device's lifetime total |
| Scenes | ✅ | ✅ | Validated create/edit/delete UI and coordinated activation share the normal device event pipeline |
| Automations | ✅ | ✅ | Typed capability/event/time/household/camera/media triggers; sustained thresholds and hysteresis; live comparisons and occupancy/time/mode/local-sunset conditions; device/scene/notification/delay/wait-until/conditional-branch/log/media actions; single/restart/queued execution; bounded retries/runtime; durable restart recovery; live run states; cooldowns and loop guards |
| Time schedules | ✅ | ✅ | Scheduled automations have CRUD UI/API and restart-safe daily reservations; hot-reloaded config routines remain intentionally read-only |
| Notifications/activity | 🟡 | ✅ | Persistent rich internal alerts/activity, realtime UI and delivery outcomes work. One policy controls title, automatic or explicit priority, sound, expiry and retry across every route. brrr, Discord, ntfy, Telegram Bot and Pushover share secret-safe destination CRUD/tests; advanced routes remain visible and testable. Destination-specific recipient rules and Android/native app transports remain |
| Dashboards | 🟡 | ✅ | Curated responsive UI works; user-custom dashboards pending |
| Users/auth/permissions | 🟡 | ✅ | Configured Argon2id accounts, HttpOnly sessions and hot-reloaded owner/member/viewer roles work; account onboarding and password-change UI pending |
| Backups/restore | 🟡 | ✅ | Versioned, validated home/state/rules/calendar/to-do/history export and owner-only restore work in memory and PostgreSQL modes; config secrets and radio-network backups remain intentionally separate |
| Voice assistants | 🟡 | ✅ | Local conversation intents work; audio and third-party assistant exposure pending |
| Add-on/plugin ecosystem | 🟡 | ✅ | Documented bidirectional HTTP/WebSocket adapter SDK works; package install, sandbox and lifecycle UI pending |

## Maintenance rule

When adding support, update this matrix in the same semantic commit. A transport is only marked ✅ after it has an end-to-end test or has been exercised with real hardware. Protocol-specific names remain confined to integration metadata and advanced diagnostics.

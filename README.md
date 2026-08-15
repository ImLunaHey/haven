# Haven

Haven is a local-first smart-home platform that models the physical home rather than exposing protocol entities. It is a Rust/Axum service with a typed event and capability model, PostgreSQL persistence, explicit virtual test devices, realtime WebSockets, REST controls, automations and scenes, paired with a responsive React interface.

See [SUPPORT.md](SUPPORT.md) for the maintained Haven versus Home Assistant compatibility matrix. It deliberately distinguishes a modelled capability from a working hardware transport.

External drivers and remote scanners use the documented bidirectional [adapter API](docs/ADAPTER_API.md). Native Bluetooth supports passive BTHome and iBeacon tracking plus explicit active GATT sessions; standard environmental and battery characteristics work automatically, while proprietary read/write characteristics use hot-reloaded typed codecs from `haven.toml`.

For a portable real-device setup, see the
[apartment hardware test kit](docs/APARTMENT_TEST_KIT.md). It separates the
native BTHome lane from the direct Zigbee coordinator lane and uses a staged
one-device validation before recommending a larger hardware purchase.

Core frontend API types are generated from Rust DTOs with `ts-rs` into
[`shared/generated`](shared/generated). `cargo test` refreshes them, so contract changes are
reviewed and committed with the backend change rather than maintained twice by hand.

## Run locally

```bash
cp haven.example.toml haven.toml
cd zwave-driver && pnpm install # only needed when native Z-Wave is enabled
make dev
cd docs-site && npm run dev # optional live documentation on :5174
```

Open `http://localhost:5173`. Vite proxies `/api` and realtime WebSockets to the backend, so the same frontend address works over LAN and Tailscale. Both processes bind to `0.0.0.0`.

`make dev` starts Docker when OrbStack is installed, waits for PostgreSQL to
become healthy, and then launches the backend and frontend together. `make
backend` applies the same infrastructure guard when only the API is needed.

The standalone documentation site runs at `http://localhost:5174` and includes a responsive, searchable [compatibility catalogue](docs-site/README.md). Its checked-in upstream catalogue deliberately stores only integration names and domains—never installation counts, percentages or popularity ranks. Run `cd docs-site && npm run sync:integrations` to refresh those names from Home Assistant's official integration metadata; Haven support stays in a separate explicit override file and defaults to unsupported.

Runtime settings live in `haven.toml`. The local file is ignored because it may contain database or MQTT credentials; `haven.example.toml` documents every setting. Pass a different path with `cargo run -- --config /path/to/haven.toml`. Once Haven has started from a config file, Settings can safely enable and configure native Bluetooth, Zigbee, Matter, HomeKit and Z-Wave controllers: owner-only changes are validated against the complete configuration, written atomically and hot-reloaded without returning network credentials or Z-Wave security keys to the browser.

Authentication is deliberately disabled by default for the frictionless local development loop. Before sharing Haven on a LAN or tailnet, generate an Argon2id password hash with `cd backend && cargo run -- --hash-password`, generate an `auth.secret` with at least 32 bytes, add an `[[auth.users]]` entry, and set `auth.enabled = true`. Configured accounts seed the native `lucid-auth` PostgreSQL store at startup; passwords are never stored in plaintext and sessions survive backend restarts. The Rust service implements the Better Auth 1.6.29 username, anonymous, passkey, session, and sign-out wire contracts used by the official React client. Passkey enrollment requires an authenticated session and WebAuthn is enabled only when `auth.passkey_rp_id` and a stable HTTPS `auth.passkey_origin` are configured (browsers also permit `http://localhost`). Once an account enrolls a passkey, password verification creates a restricted pending session and the official passkey client must upgrade it to `password_and_passkey` assurance before Haven APIs authorize access. Sessions use signed HttpOnly, same-site cookies; owners can change everything, members can operate the home without deleting configuration, viewers are read-only, and anonymous guests receive the viewer policy. Open anonymous access remains disabled unless `auth.allow_anonymous` is explicitly enabled. Login failures are rate-limited using `auth.max_attempts` and `auth.lockout_seconds`.

When `database.url` is configured, Haven requires that database at startup and
automatically applies the migrations in `backend/migrations`. This prevents a
temporary database outage from presenting an empty in-memory home. Omit
`database.url` explicitly to run with non-persistent in-memory state.

## Architecture

Every change follows one path:

```text
Integration (virtual device, native Bluetooth/BTHome/Z-Wave, MQTT or hardware adapter)
  → typed DeviceEvent
  → central state engine
  → history + automation evaluation
  → broadcast event bus
  → WebSocket
  → React capability UI
```

The UI never branches on Zigbee, Matter, BLE, or MQTT. An adapter only needs to translate its protocol payload into a typed `DeviceEvent`.

## API

Implemented endpoints include health, authentication, versioned backup/restore, home/room/device reads, persisted virtual-device creation, whole-home energy flows, capability commands, range-filtered history, automations/manual runs, scenes/activation, notifications, UniFi Network inventory, owner-only local IGD port mapping management, Protect and ONVIF cameras/events/private media, Jellyfin playback sessions/private artwork, native Sonos groups/queues/favourites/alarms, and `/api/realtime`. See the focused route modules under `backend/src/api_routes/` for the contract.

Automation inputs use a strict generated contract. Every rule explicitly defines its cooldown and reliability policy: sustained-trigger time, hysteresis, overlap mode (`single`, `restart`, or `queued`), maximum runtime and retry behavior. Delay and wait-until deadlines, action progress and queued runs are checkpointed to PostgreSQL; after a backend restart they continue under the same run ID without resetting their original deadline. Conditional branches execute in the backend through the normal scene/device event path. There are no runtime compatibility defaults or legacy-rule migrations for these fields.

## Current integration boundary

Virtual devices, native BTHome, native Zigbee, native Z-Wave, UniFi Network/Protect, Jellyfin and MQTT/Zigbee2MQTT use the same domain boundary as commands and automation actions. Physical hardware stays assigned to real rooms, while provider feeds and whole-home monitors are claimed without a room and appear under the first-class Services section; both scopes share history, automation, availability and rename behaviour. Virtual devices are added individually from Settings—there is no global simulation mode and physical devices are never implicitly simulated. Discovered BTHome, Zigbee and Z-Wave sensors can be assigned to rooms without a bridge. Native Zigbee connects directly to Silicon Labs EFR32 coordinators over ASHv2/EZSP TCP or serial, forms a fresh encrypted network only after an owner confirms the destructive operation, otherwise resumes the existing network, opens bounded pairing windows, interviews endpoints, binds supported clusters, configures standard attribute reporting, decodes reports and sends On/Off or Level commands through the coordinator. Before Haven forms a network it atomically writes an owner-downloadable, checksummed recovery copy with private file permissions; a confirmed restore can initialize another coordinator with the same identity and key. Networks formed outside Haven cannot yet be exported through the current radio driver. Device details can validate, offer, monitor and cancel bounded native Zigbee OTA images through the coordinator-owned server; actual transfer acceptance remains device-controlled. A bounded manufacturer/model quirk registry applies tested Aqara, IKEA and Sonoff behaviour without contaminating the standards path. Additional device-specific quirks and real-hardware OTA verification remain tracked in `SUPPORT.md`. Haven also owns a native persisted Matter fabric: it validates production PAA/CD attestation roots, commissions existing-network/multi-admin devices over IP, and provisions new Thread or Wi-Fi devices over BLE when local credentials are configured. Matter secrets and commissioner keys remain in private local files, and Matter config changes hot-reload. The Rust service directly supervises a bundled Z-Wave JS driver over the controller's serial port; security keys enter over stdin, stay out of process arguments and API responses, and hot reload restarts the controller cleanly. S2/SmartStart commissioning, exclusion, typed state, commands, healing and NVM recovery all remain behind the same protocol-neutral boundary. UniFi infrastructure appears as infrastructure, Protect cameras appear in Cameras and Devices, active PoE ports feed Energy as internal loads instead of fake devices, and Jellyfin playback changes can drive normal automations. UniFi per-port wattage currently comes from an undocumented local controller response—not Ubiquiti's supported Integration API—and is isolated behind its adapter. Protocol metadata belongs in advanced device details, never in normal UI state.

Run `make matter-trust` before enabling Matter. The command downloads the current production PAA and Certification Declaration signing certificates from the official `project-chip/connectedhomeip` repository at an immutable commit, validates every DER certificate, installs it under ignored local data, and atomically advances `production-current`. Test attestation roots remain opt-in and are never mixed into this store.

Internal alerts are always persisted locally. Settings manages brrr, Discord, ntfy, Telegram Bot and Pushover in one destination list, with secret-safe connect, pause, test and disconnect flows; additional `[[notifications.providers]]` routes are visible and independently testable. A shared rich-alert policy carries title, priority, sound, expiry and bounded retry behavior to every route. Native transports receive structured fields—such as Discord embeds, Slack blocks, ntfy urgency and Pushover critical delivery—while text-only transports receive an explicit title and priority prefix. Every route hot-reloads and records its outcome in Haven activity. brrr keys are sent in the `Authorization` header rather than a logged URL; see the [brrr webhook documentation](https://brrr.now/docs/) for obtaining one.

On Raspberry Pi hosts, `[rpi_power]` enables direct kernel/firmware power diagnostics. It creates a normal claimable device only when the host exposes a supported voltage interface, and its current and historical fault flags can drive notifications and automations without a bridge.

`[snmp]` connects directly to local UPS units, NAS appliances, PDUs, printers, switches, routers and other SNMP agents. SNMPv1, v2c and v3 authentication/privacy, bounded scalar polling, typed transforms, RFC1902 SET commands and MAC-table presence walks are supported. The Settings editor stores secrets only in the hot-reloaded local config; mapped values remain protocol-independent throughout Devices, History and Automations.

`[roku]` enables automatic local ECP discovery for Roku players and TVs. Haven reads installed/active apps and playback directly, then routes power, application, transport, navigation and TV volume commands through the same state/event path as every other device; no Roku account is involved.

`[psn]` adds every registered physical PlayStation as a distinct read-only Haven device using its stable account device identifier. Account-wide presence, current game, last-online time, profile/Plus status and trophy progress are exposed separately because PlayStation presence identifies a platform, not which physical console was used; Haven does not guess a room when an account has two PS5s. Requests are spaced by at least three seconds, repeated failures back off, and provider `Retry-After` instructions are honoured. Presence polls at a bounded interval while profile, registration and trophy data refresh every 15 minutes. Setup accepts the NPSSO value from PlayStation's signed-in account page, stores it only in the private local config and never returns it through the settings API. These cloud endpoints are not published by Sony for third-party automation, so Haven performs no account mutations and reports authentication expiry explicitly.

`[github]` monitors one repository through GitHub's official REST API as a read-only home service. Public repositories work without credentials; private repositories can use a fine-grained token with repository metadata read access. The token stays in the ignored local config and is represented only as configured/not-configured through the settings API. Repository health, activity timestamps and counts flow through Haven's normal history, automation and realtime path; Haven does not mutate GitHub content. GDACS and USGS earthquake feeds use the same Services boundary instead of requiring an invented room.

`[tfl]` adds all 20 current London rail and tram lines to the World page through TfL's Unified API. Haven combines line status, route sequences and arrival predictions to draw each stop-to-stop line and animate directional train markers between reported stops; the markers are estimates rather than GPS locations. Compact line-coloured station symbols open live departure boards with line, destination, platform, due-time and expected-time details. TfL detail is suppressed at global zoom levels and appears only when it is geographically useful. Train animation is isolated from the static network and paused during map gestures so panning stays responsive. The integration works without credentials at present and accepts an optional registered application key for sustained use. It is read-only, home-scoped, and hot-reloaded. The map uses OpenFreeMap's hosted Liberty style and retains the required OpenFreeMap, OpenMapTiles, OpenStreetMap, and Transport for London attribution in the UI.

`[rail]` adds Eurostar and SNCF to the same World map using their official, keyless GTFS schedules and GTFS-Realtime delay feeds. A reusable native Rust adapter bounds and parses both formats in-process, estimates current positions between predicted station times, draws active routes, and provides station arrival boards with platform information when published. Eurostar appears at a continental zoom; the much denser SNCF TGV, Intercités and TER network waits until a closer zoom, and all markers are removed during map gestures to keep navigation responsive. Each provider can be enabled independently in Settings and its attribution links directly to the official French transport-data catalogue.

`[apple_tv]` enables direct local Apple TV and HomePod discovery and Apple TV control through Haven's in-process Rust implementation. Enable the integration in Settings, pair Haven's Remote role, and enter the PIN shown by the television. Credentials remain in the ignored private `backend/data/apple-tv-native.json` store. Power, volume, installed applications, application launch, playback commands and remote navigation flow through Haven's regular device and automation paths. Existing Remote, AirPlay and Audio credentials from the former `apple-tv.json` format are imported once by Rust; fresh native pairing currently provisions the Remote role. Live now-playing metadata and AirPlay streaming remain explicit follow-up work. HomePod temperature and humidity shown by Apple Home cannot be imported from an existing Apple Home fabric because Apple does not export its HAP controller keys or provide Matter-style multi-admin sharing for those characteristics.

`[sonos]` enables direct local discovery and control without a Sonos cloud account. Haven models physical players and current room groups, publishes playback and sound state through the normal history/automation/realtime path, and provides backend-owned playback, grouping, queue, favourite and persistent speaker-alarm operations. Hardened renewable LAN event subscriptions provide immediate updates with bounded polling retained for recovery. Home-theatre bond authoring, music-service account setup and physical-player certification remain explicit compatibility work rather than assumed support.

`[upnp]` discovers standards-compatible internet gateways and media devices directly over the LAN. Gateway telemetry and renewable event subscriptions use the normal device pipeline; the Network screen also enumerates authoritative firewall mappings and lets an owner add or remove private-LAN mappings through standard IGD SOAP actions. ContentDirectory servers advertise their native search and sort support, which powers bounded title/artist/album search and server-side title ordering in the Media library. Compatible renderers get a complete SCPD-advertised `PrepareForConnection`/`ConnectionComplete` lifecycle with commands routed to their allocated transport and rendering instances. There is no refresh button: gateway events and successful commands invalidate dedicated TanStack queries automatically.

The same local listener accepts Microsoft's bounded NHED presence advertisements from Xbox 360 dashboards. A console becomes a claimable device using its stable advertised UUID; renewable leases, explicit departure messages and UniFi client correlation provide availability, dashboard version and network placement through Haven's normal history, automation and realtime path. Exact foreground-title and hardware telemetry remain outside this stock-dashboard signal and require a separate console-side transport.

`[onvif]` enables native local camera discovery and explicit camera setup. Haven uses WS-Security digest authentication, negotiates the Device service catalogue and Media v1 or Media2 profiles—including Media2-only cameras—then proxies selected snapshots and RTSP profiles without exposing credentials. Advertised Recording and Search services provide bounded, automatically closed archive searches with human recording names, time coverage, status, retention and track types in camera details. Cameras advertising the Replay service can play those recordings through an origin-locked, opaque-ID, backend-supervised stream without exposing a recording token or RTSP credential to the browser. PullPoint motion/input notifications become normal camera events, while bounded PTZ, preset, camera-advertised image, infrared, autofocus and lens-wiper commands originate from the camera detail view. Confirmed control state returns through the standard capability, history, automation and realtime pipeline. Every setting hot-reloads; see `haven.example.toml` for the complete secret-safe shape.

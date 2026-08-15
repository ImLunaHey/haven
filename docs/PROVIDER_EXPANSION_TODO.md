# Provider expansion delivery checklist

This checklist tracks the next native Haven provider programme. Comparison-platform code is used
only to research provider behavior and fixtures. Production adapters run in Haven's Rust process,
use provider or device APIs directly, and publish protocol-independent Haven capabilities.

## Shared acceptance criteria

- [x] Typed, validated, hot-reloaded configuration with redacted credentials and complete examples
- [x] Stable provider identities, bounded requests, explicit availability, retries, and restart recovery
- [x] Observed or advertised capabilities only; no product-name-only control claims
- [x] Confirmed changes use Haven persistence, history, activity, automation, and realtime delivery
- [x] Settings covers disabled, incomplete, credential replacement, loading, error, and disconnect states
- [ ] Fixture tests cover malformed data, authentication, rate limits, partial outages, and commands
- [x] Hardware/account-dependent gaps remain explicit in the compatibility matrix

## Ring completion

Cloud-backed use of Ring's account API. Haven retains the existing verification-code login and
rotating tokens, then adds entitlement-aware event and recording coverage. Ring does not publish a
supported general-purpose device API or a documented push subscription for this client boundary;
Haven must not label bounded event reconciliation as provider push.

- [x] Reconcile retained doorbell/camera event history without duplicating events
- [x] Proxy entitled recordings through opaque Haven identifiers without exposing account tokens or URLs
- [x] Import advertised alarm base stations, keypads, contact, motion, flood/freeze, smoke/CO, and range extenders
- [x] Map alarm mode, sensor state, battery, tamper, connectivity, siren, and only advertised controls
- [x] Preserve active-ding polling as recovery and clearly report subscription/permission limitations

## Google Nest Device Access

Cloud-backed use of Google's official Smart Device Management API. Configuration owns the Device
Access project, OAuth client, renewable account token, Pub/Sub subscription, and explicit polling
bounds. Without Google connectivity, Haven retains last confirmed state and marks devices unavailable.

- [x] Refresh OAuth tokens and enumerate devices through bounded SDM requests
- [x] Pull and acknowledge Pub/Sub events with timestamp-based ordering and polling recovery
- [x] Map thermostats, cameras, doorbells, connectivity, ambient state, and event images
- [x] Send only trait-advertised thermostat mode and setpoint commands
- [ ] Generate only advertised RTSP/WebRTC streams and keep expiring stream credentials backend-only

## Reolink completion

Hybrid local use of Reolink's HTTPS API plus the camera's advertised ONVIF/RTSP services. Vendor
capabilities augment open camera standards; Haven reconciles identities rather than creating two
devices for one physical camera.

- [x] Prefer host and channel hardware UIDs so identities survive DHCP and recorder channel movement
- [x] Reconcile Reolink channels with matching ONVIF devices while preserving provider diagnostics
- [x] Add renewable local event subscriptions with bounded long-poll/poll recovery
- [x] Expose private RTSP live channels and retained recording search/playback where advertised
- [x] Cover multi-channel recorders, permission-limited accounts, session expiry, and partial channels

## Yale Home and August

Cloud-backed use of the Yale Access account service shared by Yale Home and August products. Each
brand keeps a distinct onboarding identity and device namespace while the focused adapter shares
authentication, inventory, activity, and command behavior. No bridge or comparison platform is a
runtime dependency.

- [x] Implement separate official OAuth onboarding, renewable credentials, and disconnect for both brands
- [x] Enumerate account houses, locks, DoorSense state, keypads, and doorbells with stable provider identifiers
- [x] Map lock, door/contact, battery, doorbell events, snapshots, and connectivity
- [x] Send lock/unlock only for writable locks and confirm state through account polling
- [x] Recover doorbell events with bounded activity polling and keep shared/permission-limited locks read-only
- [ ] Add regional account variants, renewable push delivery, uncommon tamper/keypad activity fields, and live doorbell media when provider contracts advertise them

## Netatmo

Cloud-backed use of the official Netatmo Connect API. The initial provider slice covers Energy,
Security, Weather, and Aircare products that the account grants to Haven. OAuth credentials and
refresh tokens remain backend-only; local HomeKit availability is a separate protocol path.

- [x] Refresh OAuth tokens and enumerate homes, modules, rooms, schedules, cameras, weather stations, and Aircare monitors
- [x] Map reported heating modes/setpoints, boiler activity, room temperature, energy, weather, and indoor-air telemetry
- [x] Map doors, occupancy, camera health, smoke/CO state, battery, signal, and retained provider events when advertised
- [x] Send only reported home mode, thermostat mode/setpoint, camera monitoring, floodlight, switch, and brightness commands; retain public-API sirens as read-only
- [x] Register secret-path HTTPS webhook events when configured, with bounded polling recovery
- [ ] Add browser-compatible WebRTC/HLS live view, retained recording playback, uncommon modules, and representative-account certification

## Nuki Bridge

Local runtime use of the official Bridge HTTP API, with optional provider-assisted setup discovery.
Haven serializes requests because the Bridge accepts only one at a time and reads cached `/list`
state during normal polling so battery devices are not repeatedly awakened.

- [x] Add guided discovery, manual setup, physical-button authorization, secret redaction, and hot reload
- [x] Import Smart Locks, Smart Doors, Door Sensors, paired Keypad battery state, and Openers with stable identities
- [x] Map protected lock/unlock, unlatch, electric-strike, and ring-to-open controls with confirmed readback
- [x] Register timestamp-ordered secret callbacks while preserving polling recovery and other callback clients
- [x] Cover malformed/partial inventory, authentication, rate limits, offline devices, command exchange, and callback ordering
- [ ] Certify representative Bridge and access hardware; keep keypad-user identity and unbridged products explicit gaps

## Research and certification record

Protocol research uses Home Assistant Core revision
`caf876d6eeb9704ad4a6460905f0a888c168cbd4` and the dependency versions pinned by that revision:
`ring-doorbell 0.9.14`, `google-nest-sdm 9.1.2`, `reolink-aio 0.21.8`, `yalexs 9.2.10`,
`yalexs-ble 3.3.1`, `pyatmo 9.7.0`, and `pynuki 1.6.3`. Official Google Device Access, Discord webhook,
Netatmo Connect, and Nuki Bridge HTTP API v1.13.0 documentation was checked on 15 August 2026. These inputs establish wire behavior only;
Haven does not import their entity models, configuration vocabulary, Python runtime, or libraries.

No Ring Alarm, Google Nest Device Access project, Reolink recorder, Yale/August account, Netatmo
account, or Nuki Bridge/access hardware is available in this workspace. Software and fixture coverage
must therefore remain Partial until representative accounts and hardware pass Haven's
installation-observed certification.

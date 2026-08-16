# Secure access and environmental integration delivery checklist

This checklist records the native provider slices selected for locks, heating, coverings, access,
alarms, water protection, and entry communication. Comparison-platform implementations are protocol
research only. Every production adapter runs in Haven's Rust process and emits Haven capabilities.

## Shared acceptance criteria

- [x] Typed, validated, hot-reloaded configuration with redacted credentials
- [x] Stable provider identities, bounded requests, explicit availability, and restart recovery
- [x] Advertised or observed controls only; no model-name-only capability claims
- [x] Confirmed observations use Haven's persistence, history, automation, and realtime pipeline
- [x] Settings UI covers disabled, incomplete, replacement-credential, loading, and error states
- [ ] Fixture tests cover malformed responses, authentication, rate limits, offline devices, and commands
- [x] Hardware/account-dependent gaps remain explicit in the compatibility matrix

## SwitchBot Cloud

Cloud-backed use of SwitchBot's signed API v1.1. The account token and client secret stay in Haven's
private configuration. Stable `deviceId` values identify devices. Bounded polling remains available
when webhook delivery is not configured.

- [x] Discover supported locks, curtains, blind tilts, roller shades, garage openers, and radiator valves
- [x] Map lock, cover position/tilt/state, garage-door state, temperature, target temperature, HVAC mode,
      climate preset, battery, and connectivity
- [x] Send lock/unlock, open/close/stop/position/tilt, thermostat-mode, and target-temperature commands
- [x] Handle signed-request authentication, API status codes, offline hubs/devices, and rate limits
- [x] Do not promise local/offline operation; retain last confirmed state and mark devices unavailable

## Somfy TaHoma local developer mode

Local-only use of the official TaHoma developer-mode API. Users generate a bearer token in TaHoma;
Haven talks directly to the gateway over HTTPS. The token, gateway host, and explicit private-CA TLS
policy are the complete credential boundary. Devices remain useful during an internet outage.

- [x] Read `/setup`, preserve each `deviceURL`, and map only reported state and command definitions
- [x] Support advertised locks, heating controls, shutters, blinds, curtains, gates, garage doors,
      alarm panels, and sirens
- [x] Register/fetch/unregister the local event listener, with setup polling as bounded recovery
- [x] Submit commands through `/exec/apply` and reconcile resulting device events
- [x] Treat assumed-state RTS devices and unsupported widget-specific controls explicitly

## Flo by Moen

Cloud-polled first-party account integration for Flo shutoff valves and leak detectors. Credentials are
used only for token acquisition and never returned through Haven's API. Provider device IDs remain
stable across refreshes; no offline valve operation is claimed.

- [x] Enumerate account locations and devices, refresh expiring tokens, and bound every request
- [x] Map valve position, leak/problem state, flow, pressure, water temperature, humidity, battery,
      daily usage, system mode, and availability when present
- [x] Send open/close commands and publish the subsequent confirmed device response
- [x] Cover password replacement, authentication failure, partial device outages, and unknown fields

## DoorBird

Direct LAN integration using DoorBird's published LAN API. A dedicated device user supplies Basic
credentials. Snapshots and talkback remain proxied through authenticated Haven endpoints, so device
credentials never reach the browser.

- [x] Read stable identity and capabilities from `info.cgi`, expose snapshots, and monitor doorbell and
      motion events with reconnects
- [x] Support only relays reported by the device and guard door-unlock commands as protected controls
- [x] Proxy bounded G.711 mu-law talkback from a browser microphone to `audio-transmit.cgi`
- [x] Surface speaker/microphone availability and clear permission/pre-emption failures
- [x] Keep cloud recordings and SIP configuration outside this LAN integration

## Nuki Bridge

Local runtime use of Nuki's Bridge HTTP API. Haven reads the Bridge's cached inventory instead of
repeatedly waking battery locks, serializes all Bridge requests, and keeps the plain API token in
private configuration. The official discovery service and physical-button authorization are optional
setup helpers; a manually configured bridge remains local during normal operation.

- [x] Discover published bridges on demand, support physical-button authorization, and retain manual setup
- [x] Preserve stable device type/ID identities for Smart Locks, Smart Doors, and Openers
- [x] Map lock/opener state, Door Sensor contact, battery/charging, keypad low-battery, and ring activity
- [x] Protect lock/unlock, unlatch, electric-strike, and ring-to-open controls and confirm state afterward
- [x] Register secret-path callbacks without replacing other clients' slots, with bounded polling recovery
- [x] Cover malformed/partial inventory, authentication, rate limits, offline devices, commands, callback ordering, and credential replacement in fixtures
- [ ] Certify representative Bridge, Smart Lock, Smart Door, Door Sensor, Keypad, and Opener hardware

## Bosch Smart Home Controller

Direct local use of Bosch's published controller API. Haven generates a dedicated RSA client identity,
registers it during the controller's physical-button pairing window, trusts only Bosch's productive
controller root CA, and confines every request to the paired literal local IP. The system password,
certificate, and private key stay in backend configuration; only a paired/redacted marker reaches the UI.

- [x] Discover Controller I/II over mDNS, retain manual local-IP setup, and guide each button gesture
- [x] Pair with a dedicated restricted client certificate without returning private material to the browser
- [x] Preserve stable controller/device/service identities and isolate malformed or unavailable devices
- [x] Map observed climate, valve, shutter/blind, contact, leak, switch, meter, battery, alarm, and siren state
- [x] Constrain heating, cover, switch, water-valve, and intrusion commands and read authoritative state back
- [x] Consume JSON-RPC long-poll events, renew subscriptions before expiry, and perform bounded full recovery
- [x] Protect intrusion and water-alarm domains; keep undocumented direct Outdoor Siren activation read-only
- [ ] Add representative Controller I/II and heating, covering, alarm, leak, and siren hardware certification
- [ ] Add Bosch camera media/talkback only if Bosch publishes a stable local contract for it

## Research and certification record

Protocol research uses Home Assistant Core revision
`caf876d6eeb9704ad4a6460905f0a888c168cbd4`, `switchbot-api 2.13.0`, `pyoverkiz 2.1.0`,
`aioflo 2021.11.0`, Somfy TaHoma Developer Mode revision
`3eae7a51ba55eee28649319942239aab7b139eb7`, DoorBird LAN API revision 0.28, `pynuki 1.6.3`,
the official Nuki Bridge HTTP API v1.13.0, Home Assistant Core revision
`a6a19db11744d50ea31c6bbcdd3160e3ea290c6b`, `boschshcpy 0.6.4` at revision
`667464524e829fdd3403d18b065803727deb5f5b`, and Bosch's official Local API documentation
at `https://local.apidocs.bosch-smarthome.com/`, checked on 16 August 2026. These sources define wire behavior and fixture cases
only; Haven does not import their platform entities or runtime code.

No provider accounts or representative hardware are available in this workspace. Software and fixture
tests can certify parsing, signing, command authoring, secret redaction, lifecycle state, and frontend
interactions. Real account login, physical motion, motor/lock/valve movement, alarm arming, relay
operation, Nuki motor/strike movement, Bosch pairing/device motion/alarm behavior, audio quality, and reconnect behavior remain hardware-dependent
certification gaps.

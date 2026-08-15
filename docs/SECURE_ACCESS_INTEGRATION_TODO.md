# Secure access and environmental integration delivery checklist

This checklist records the native provider slices selected for locks, heating, coverings, access,
alarms, water protection, and entry communication. Comparison-platform implementations are protocol
research only. Every production adapter runs in Haven's Rust process and emits Haven capabilities.

## Shared acceptance criteria

- [ ] Typed, validated, hot-reloaded configuration with redacted credentials
- [ ] Stable provider identities, bounded requests, explicit availability, and restart recovery
- [ ] Advertised or observed controls only; no model-name-only capability claims
- [ ] Confirmed observations use Haven's persistence, history, automation, and realtime pipeline
- [ ] Settings UI covers disabled, incomplete, replacement-credential, loading, and error states
- [ ] Fixture tests cover malformed responses, authentication, rate limits, offline devices, and commands
- [ ] Hardware/account-dependent gaps remain explicit in the compatibility matrix

## SwitchBot Cloud

Cloud-backed use of SwitchBot's signed API v1.1. The account token and client secret stay in Haven's
private configuration. Stable `deviceId` values identify devices. Bounded polling remains available
when webhook delivery is not configured.

- [ ] Discover supported locks, curtains, blind tilts, roller shades, garage openers, and radiator valves
- [ ] Map lock, cover position/tilt/state, garage-door state, temperature, target temperature, HVAC mode,
      climate preset, battery, and connectivity
- [ ] Send lock/unlock, open/close/stop/position/tilt, thermostat-mode, and target-temperature commands
- [ ] Handle signed-request authentication, API status codes, offline hubs/devices, and rate limits
- [ ] Do not promise local/offline operation; retain last confirmed state and mark devices unavailable

## Somfy TaHoma local developer mode

Local-only use of the official TaHoma developer-mode API. Users generate a bearer token in TaHoma;
Haven talks directly to the gateway over HTTPS. The token, gateway host, and explicit private-CA TLS
policy are the complete credential boundary. Devices remain useful during an internet outage.

- [ ] Read `/setup`, preserve each `deviceURL`, and map only reported state and command definitions
- [ ] Support advertised locks, heating controls, shutters, blinds, curtains, gates, garage doors,
      alarm panels, and sirens
- [ ] Register/fetch/unregister the local event listener, with setup polling as bounded recovery
- [ ] Submit commands through `/exec/apply` and reconcile resulting device events
- [ ] Treat assumed-state RTS devices and unsupported widget-specific controls explicitly

## Flo by Moen

Cloud-polled first-party account integration for Flo shutoff valves and leak detectors. Credentials are
used only for token acquisition and never returned through Haven's API. Provider device IDs remain
stable across refreshes; no offline valve operation is claimed.

- [ ] Enumerate account locations and devices, refresh expiring tokens, and bound every request
- [ ] Map valve position, leak/problem state, flow, pressure, water temperature, humidity, battery,
      daily usage, system mode, and availability when present
- [ ] Send open/close commands and publish the subsequent confirmed device response
- [ ] Cover password replacement, authentication failure, partial device outages, and unknown fields

## DoorBird

Direct LAN integration using DoorBird's published LAN API. A dedicated device user supplies Basic
credentials. Snapshots and talkback remain proxied through authenticated Haven endpoints, so device
credentials never reach the browser.

- [ ] Read stable identity and capabilities from `info.cgi`, expose snapshots, and monitor doorbell and
      motion events with reconnects
- [ ] Support only relays reported by the device and guard door-unlock commands as protected controls
- [ ] Proxy bounded G.711 mu-law talkback from a browser microphone to `audio-transmit.cgi`
- [ ] Surface speaker/microphone availability and clear permission/pre-emption failures
- [ ] Keep cloud recordings and SIP configuration outside this LAN integration

## Research and certification record

Protocol research uses Home Assistant Core revision
`caf876d6eeb9704ad4a6460905f0a888c168cbd4`, `switchbot-api 2.13.0`, `pyoverkiz 2.1.0`,
`aioflo 2021.11.0`, Somfy TaHoma Developer Mode revision
`3eae7a51ba55eee28649319942239aab7b139eb7`, and DoorBird LAN API revision 0.28. These sources define
wire behavior and fixture cases only; Haven does not import their platform entities or runtime code.

No provider accounts or representative hardware are available in this workspace. Software and fixture
tests can certify parsing, signing, command authoring, secret redaction, lifecycle state, and frontend
interactions. Real account login, physical motion, motor/lock/valve movement, alarm arming, relay
operation, audio quality, and reconnect behavior remain hardware-dependent certification gaps.

# Device integration delivery checklist

This checklist tracks the native Haven integrations requested for the current delivery. External
implementations, including Home Assistant adapters and their upstream libraries, are protocol
research only. Production behavior stays in-process and maps provider data into Haven devices,
capabilities, history, automations, diagnostics, and realtime updates.

## Shared acceptance criteria

- [x] Typed configuration with validation, redacted secrets, example configuration, and safe defaults
- [x] Focused native Rust transports with bounded requests, timeouts, polling recovery, and typed errors
- [x] Stable provider/device identity, deduplicated inventory, availability, and restart recovery
- [x] Observed capabilities only; controls are exposed only when the device advertises support
- [x] Confirmed state changes use the normal Haven persistence/history/automation/realtime pipeline
- [x] Settings/onboarding UI with loading, empty, error, credential-replacement, and disabled states
- [x] Generated TypeScript contracts, centralized query keys, and focused frontend interaction tests
- [x] Secret-safe fixtures, logs, diagnostics, API responses, and snapshots
- [x] Fixture certification evidence and explicit hardware/account-dependent limitations
- [x] Backend tests, frontend lint/tests/build, strict Clippy, React Doctor, and structural audit

## Tuya and Smart Life

Cloud-backed account integration sharing one provider adapter while retaining separate onboarding
choices. It should enumerate the account's homes and devices, map standard functions to Haven
capabilities, send supported commands, and keep stable provider device IDs. Local device operation is
not promised unless the provider exposes sufficient local credentials and protocol metadata.

- [x] Confirm current account authorization and regional endpoint behavior from upstream sources
- [x] Implement signed provider requests, token refresh, pagination, throttling, and error mapping
- [x] Support common switches, lights, outlets, covers, climate devices, sensors, and energy readings
- [x] Add Tuya and Smart Life onboarding identities backed by the shared adapter
- [x] Cover expired credentials, permission-limited devices, unknown functions, and partial outages

## TP-Link Kasa and Tapo

Local-first LAN integration using device discovery and the protocol generation advertised by each
device. Devices remain controllable without an internet connection after successful local setup.

- [x] Confirm discovery, legacy encryption, and authenticated protocol variants from upstream sources
- [x] Implement bounded local discovery, legacy/KLAP handshake handling, encryption, and polling recovery
- [x] Support advertised plug, switch, bulb, dimmer, strip and energy state from the implemented transports
- [x] Preserve stable hardware identity across DHCP address changes
- [x] Cover unsupported firmware, authentication-required devices, and command confirmation

## Reolink

Hybrid local camera integration using Reolink's local HTTPS API alongside Haven's existing ONVIF,
RTSP, recording, replay, PTZ, and event support. The vendor adapter adds only capabilities that cannot
be obtained reliably from the open camera standards.

- [x] Confirm login/session, channel, event, stream, and doorbell behavior upstream
- [x] Add stable UID/channel identity and reconcile with an existing ONVIF camera instead of duplicating it
- [x] Support camera/doorbell status, polled motion/person/vehicle/visitor state, siren, floodlight, snapshots and PTZ presets when advertised
- [x] Add renewable PullPoint events, private advertised RTSP live view, and bounded retained recording search/playback
- [x] Keep credentials local and make per-host TLS verification policy explicit
- [x] Cover multi-channel recorders, permission-limited accounts, event reconnect, session expiry, and partial channel refreshes

## SmartThings

Cloud-backed first-party SmartThings REST integration for locations and devices owned by the account.
The initial lifecycle may poll with bounded intervals; event subscriptions must be introduced only
with a complete webhook verification and renewal design.

- [x] Confirm authorization, pagination, capability status, command, rate-limit, and subscription behavior upstream
- [x] Implement token-authenticated locations/devices/status/commands with typed error handling
- [x] Map common switch, light, lock, cover, climate, sensor, battery, and energy capabilities
- [x] Preserve provider device IDs and location/room metadata
- [x] Cover revoked tokens, missing scopes, unsupported capabilities, and rate limits

## Roborock

Cloud-backed account integration for Roborock vacuums. It should expose confirmed vacuum state and
only commands supported by the reported model; map and consumable details are optional until their
encrypted payload and lifecycle are fully verified.

- [x] Confirm regional account discovery, token lifecycle, device metadata, RPC transport, and command IDs upstream
- [x] Implement account/session and encrypted MQTT RPC boundaries with redacted credentials and bounded waits
- [ ] Support status, battery, cleaning progress, errors, consumables, start/pause/stop, dock, locate, and fan mode
- [x] Preserve device IDs across account refresh and recover polling after reconnect
- [x] Cover unsupported regions/models, offline devices, command rejection, and the current email-code login flow

## Ring

Cloud-backed account integration for Ring doorbells, cameras, alarms, and supported sensors. Video and
event access must respect the account's entitlements; Haven must not imply that subscription-only
recordings are available.

- [x] Confirm authentication, 2FA, refresh-token, device inventory, health, event, and recording behavior upstream
- [x] Implement persisted token refresh and account/device polling with explicit rate-limit handling
- [x] Support doorbell/motion events, camera health, battery, siren/light controls, and alarm/sensor state when advertised
- [x] Preserve stable device IDs and poll active dings without duplicating device identity
- [x] Cover 2FA challenge, revoked tokens, missing subscription features, and shared-device inventory

## Delivery record

- [x] Record Home Assistant and upstream source revisions used for protocol research
- [x] Record which flows were validated with real hardware/accounts and which remain fixture-tested
- [x] Commit every coherent adapter, vertical slice, frontend surface, and final validation separately
- [x] Leave the branch with an empty index and clean worktree

## Research and validation record

Protocol research used Home Assistant Core revisions
`caf876d6eeb9704ad4a6460905f0a888c168cbd4` and
`0308f01b295a8ecfef9938b67514aa1b7b95e5bc`, plus the dependency versions pinned by their manifests:
`tuya-device-sharing-sdk 0.2.14`, `tuya-device-handlers 0.0.26`, `python-kasa 0.10.2`,
`reolink-aio 0.21.8`, `pysmartthings 4.0.1`, `python-roborock 5.31.1`, and
`ring-doorbell 0.9.14`. Those sources were used only to establish provider protocol behavior;
Haven's production adapters are native, in-process Rust implementations.

TP-Link encrypted discovery and address-migration behavior was additionally checked against
`python-kasa` master revision `a29d0610bacd084a2197a7025cf083d4d2a51b02`. Haven authors the
RSA-keyed UDP discovery exchange itself and does not execute or bundle that Python implementation.

SmartThings location and room enrichment was additionally checked on 2026-08-16 against the
[first-party API quick start](https://developer.smartthings.com/docs/getting-started/quickstart) and
[Core SDK location example](https://developer.smartthings.com/docs/sdks/core/). Location reads use
the documented `r:locations` scope; provider placement remains advisory and separate from Haven's
own room identity.

The transports, cryptography, parsing, state mapping, error handling, secret redaction, generated
contracts, and onboarding interactions are fixture-tested. No Tuya/Smart Life cloud project,
SmartThings account, TP-Link device, Reolink camera/NVR, Roborock vacuum, or Ring account was
available in this workspace, so real-account and physical-hardware certification remains required
before changing these entries from partial to fully certified support.

Known post-MVP boundaries are explicit: TP-Link SMART AES devices are not yet supported; configured
devices without a discoverable hardware identity cannot automatically follow DHCP changes; Reolink still
requires representative camera/NVR certification and recorded-audio validation; SmartThings
OAuth onboarding and verified webhook subscriptions remain unavailable, and provider placement
never automatically moves a claimed device; Roborock non-V1 protocols, consumables, maps and fan
mode remain read-only/unavailable; Ring uses bounded event reconciliation rather than an
undocumented push contract, and WebRTC live view plus complete Ring Alarm commands remain
unavailable.

Final validation passed with 1,396 backend tests, 443 frontend tests, strict Clippy across every
backend target, frontend and documentation lint/production builds, 23 documentation catalogue
tests, and a 100/100 React Doctor result. The structural audit improved from 73 to 71 legacy signals,
confirmed the new provider adapters remain modular, and found no interpreter, CLI, helper-process,
or sidecar runtime dependency; Reolink
live view deliberately reuses Haven's existing supervised private camera renderer.

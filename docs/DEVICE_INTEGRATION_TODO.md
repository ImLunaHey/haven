# Device integration delivery checklist

This checklist tracks the native Haven integrations requested for the current delivery. External
implementations, including Home Assistant adapters and their upstream libraries, are protocol
research only. Production behavior stays in-process and maps provider data into Haven devices,
capabilities, history, automations, diagnostics, and realtime updates.

## Shared acceptance criteria

- [ ] Typed configuration with validation, redacted secrets, example configuration, and safe defaults
- [ ] Focused native Rust transport with bounded requests, timeouts, retry/backoff, and typed errors
- [ ] Stable device identity, deduplicated discovery, availability, and recovery after restart
- [ ] Observed capabilities only; controls are exposed only when the device advertises support
- [ ] Confirmed state changes use the normal Haven persistence/history/automation/realtime pipeline
- [ ] Settings/onboarding UI with loading, empty, error, credential-replacement, and disabled states
- [ ] Generated TypeScript contracts, centralized query keys, and focused frontend interaction tests
- [ ] Secret-safe fixtures, logs, diagnostics, API responses, and snapshots
- [ ] Capability certification evidence and explicit hardware/account-dependent limitations
- [ ] Backend tests, frontend lint/tests/build, strict Clippy, React Doctor, and structural audit

## Tuya and Smart Life

Cloud-backed account integration sharing one provider adapter while retaining separate onboarding
choices. It should enumerate the account's homes and devices, map standard functions to Haven
capabilities, send supported commands, and keep stable provider device IDs. Local device operation is
not promised unless the provider exposes sufficient local credentials and protocol metadata.

- [ ] Confirm current account authorization and regional endpoint behavior from upstream sources
- [ ] Implement signed provider requests, token refresh, pagination, throttling, and error mapping
- [ ] Support common switches, lights, outlets, covers, climate devices, sensors, and energy readings
- [ ] Add Tuya and Smart Life onboarding identities backed by the shared adapter
- [ ] Cover expired credentials, permission-limited devices, unknown functions, and partial outages

## TP-Link Kasa and Tapo

Local-first LAN integration using device discovery and the protocol generation advertised by each
device. Devices remain controllable without an internet connection after successful local setup.

- [ ] Confirm discovery, legacy encryption, and authenticated protocol variants from upstream sources
- [ ] Implement bounded local discovery, handshake/session handling, encryption, and retry behavior
- [ ] Support common plugs, switches, bulbs, strips, dimmers, sensors, and energy readings
- [ ] Preserve stable hardware identity across DHCP address changes
- [ ] Cover unsupported firmware, authentication-required devices, and command confirmation

## Reolink

Hybrid local camera integration using Reolink's local HTTPS API alongside Haven's existing ONVIF,
RTSP, recording, replay, PTZ, and event support. The vendor adapter adds only capabilities that cannot
be obtained reliably from the open camera standards.

- [ ] Confirm login/session, discovery, channel, event, stream, and doorbell behavior upstream
- [ ] Add stable UID/channel identity and reconcile with an existing ONVIF camera instead of duplicating it
- [ ] Support camera/doorbell status, motion/person/vehicle/visitor events, siren, floodlight, and PTZ when advertised
- [ ] Keep credentials local and tolerate self-signed certificates without disabling validation globally
- [ ] Cover multi-channel recorders, permission-limited accounts, event reconnect, and session expiry

## SmartThings

Cloud-backed first-party SmartThings REST integration for locations and devices owned by the account.
The initial lifecycle may poll with bounded intervals; event subscriptions must be introduced only
with a complete webhook verification and renewal design.

- [ ] Confirm authorization, pagination, capability status, command, rate-limit, and subscription behavior upstream
- [ ] Implement token-authenticated locations/devices/status/commands with typed error handling
- [ ] Map common switch, light, lock, cover, climate, sensor, battery, and energy capabilities
- [ ] Preserve provider device IDs and location/room metadata
- [ ] Cover revoked tokens, missing scopes, unsupported capabilities, and rate limits

## Roborock

Cloud-backed account integration for Roborock vacuums. It should expose confirmed vacuum state and
only commands supported by the reported model; map and consumable details are optional until their
encrypted payload and lifecycle are fully verified.

- [ ] Confirm regional account discovery, token lifecycle, device metadata, RPC transport, and command IDs upstream
- [ ] Implement account/session and device RPC boundaries with redacted credentials and bounded retries
- [ ] Support status, battery, cleaning progress, errors, consumables, start/pause/stop, dock, locate, and fan mode
- [ ] Preserve device IDs across account refresh and recover subscriptions/polling after reconnect
- [ ] Cover captcha/2FA requirements, unsupported regions/models, offline devices, and command rejection

## Ring

Cloud-backed account integration for Ring doorbells, cameras, alarms, and supported sensors. Video and
event access must respect the account's entitlements; Haven must not imply that subscription-only
recordings are available.

- [ ] Confirm authentication, 2FA, refresh-token, device inventory, health, event, and recording behavior upstream
- [ ] Implement token refresh and account/device polling with explicit rate-limit handling
- [ ] Support doorbell/motion events, camera health, battery, siren/light controls, and alarm/sensor state when advertised
- [ ] Preserve stable device IDs and reconnect event delivery without duplicating notifications
- [ ] Cover 2FA challenge, revoked tokens, missing subscription features, and permission-limited shared devices

## Delivery record

- [ ] Record Home Assistant and upstream source revisions used for protocol research
- [ ] Record which flows were validated with real hardware/accounts and which remain fixture-tested
- [ ] Commit every coherent adapter, vertical slice, frontend surface, and final validation separately
- [ ] Leave the branch with an empty index and clean worktree

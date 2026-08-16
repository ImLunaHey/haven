# Haven

Haven is a local-first home automation platform built around the home, not the
protocols behind it. Devices expose typed capabilities, so the same controls,
history, scenes, and automations work whether state arrived through a native
radio, a local network integration, MQTT, or an external adapter.

The project combines a Rust/Axum backend, PostgreSQL persistence, realtime
WebSockets, and a responsive React interface. It is under active development
and is not yet a packaged consumer release.

## What Haven provides

- A room-first model for physical devices and a separate Services area for
  provider feeds and whole-home infrastructure.

- Native integrations that run in the Haven process wherever practical, with
  protocol details kept out of the user-facing device model.

- Typed capabilities for lighting, locks, climate, coverings, cameras, alarms,
  media, energy, presence, and environmental sensors.

- Persisted scenes, automations, history, notifications, and realtime updates.

- Explicit discovery and claiming: physical devices are never silently
  replaced by simulations or assigned to invented rooms.

- Secret-safe configuration, owner/member/viewer access, passkeys, backups,
  and local owner recovery.

Exact provider coverage and real-hardware certification are tracked in the
[compatibility matrix](SUPPORT.md). A modelled capability is not presented as
verified hardware support until its transport and representative devices have
also been tested.

## Quick start

### Requirements

- Current stable Rust with Rust 2024 edition support

- Node.js 20 or later with npm

- Docker with Docker Compose

- pnpm only when using the bundled native Z-Wave driver

### Run Haven

```bash
cp haven.example.toml haven.toml
npm --prefix frontend install
make dev
```

Open [http://localhost:5173](http://localhost:5173). The backend listens on
`http://localhost:8080`; Vite proxies API and WebSocket traffic to it.

`make dev` starts the PostgreSQL and MQTT development services, waits for
PostgreSQL to become healthy, and then runs the backend and frontend together.
Use `make backend` to run only the API after starting the same infrastructure.

To enable native Z-Wave development, install its driver dependencies once:

```bash
make zwave-driver
```

The documentation site is a separate application:

```bash
npm --prefix docs-site install
make docs
```

It is served at [http://localhost:5174](http://localhost:5174).

## Configuration and security

Runtime settings live in `haven.toml`. Copy
[`haven.example.toml`](haven.example.toml) as a starting point; it documents
every supported setting. The local file is ignored by Git because it can
contain database credentials, radio keys, and provider tokens.

Authentication is disabled in the development configuration. Enable it before
exposing Haven on a LAN or tailnet:

1. Generate a password hash with
   `cd backend && cargo run -- --hash-password`.

2. Add an `auth.secret` of at least 32 bytes and an `[[auth.users]]` entry
   to `haven.toml`.

3. Set `auth.enabled = true`.

Passkeys additionally require a stable HTTPS relying-party ID and origin.
Browsers also permit `http://localhost` for local development.

If the only owner loses both password and MFA access, stop Haven and run:

```bash
cd backend
cargo run -- --recover-owner USERNAME
```

This host-only recovery path resets the owner's credentials, revokes existing
sessions, and requires a password change at the next sign-in. There is no
equivalent HTTP endpoint.

## Architecture

Every integration feeds the same protocol-neutral state pipeline:

```text
native integration or adapter
          |
          v
   typed DeviceEvent
          |
          v
 central state engine
    |           |
    v           v
 history    automations
    |           |
    +-----+-----+
          v
 realtime event bus
          |
          v
 React capability UI
```

The frontend does not branch on Zigbee, Matter, Bluetooth, Z-Wave, or MQTT.
Integrations translate their protocol into typed state and commands; the rest
of Haven consumes those shared capabilities.

Rust DTOs generate the frontend contracts in
[`shared/generated`](shared/generated). Backend tests refresh these files, so
contract changes are reviewed and committed with their Rust source instead of
being maintained twice.

## Repository map

| Path | Purpose |
| --- | --- |
| [`backend/`](backend) | Axum API, integrations, state engine, persistence, and automation runtime |
| [`frontend/`](frontend) | Main React application |
| [`shared/generated/`](shared/generated) | TypeScript contracts generated from Rust DTOs |
| [`docs-site/`](docs-site) | Searchable compatibility documentation |
| [`docs/`](docs) | Adapter, hardware, and acceptance documentation |
| [`zwave-driver/`](zwave-driver) | Bundled Z-Wave JS process supervised by Haven |
| [`scripts/`](scripts) | Development, persistence, trust-store, and maintenance helpers |

## Development

Run the complete repository check with:

```bash
make test
```

That runs backend tests and Clippy, validates the Z-Wave driver syntax, and
lints/builds both React applications. During frontend work, also run its unit
tests and React Doctor:

```bash
npm --prefix frontend test
npm --prefix frontend run doctor -- --scope full --no-cache
```

Useful focused commands:

```bash
cd backend && cargo fmt --check
cd backend && cargo test
npm --prefix frontend run lint
npm --prefix frontend run build
npm --prefix docs-site run test
```

## Integration and hardware documentation

- [Compatibility and certification matrix](SUPPORT.md)

- [External adapter API](docs/ADAPTER_API.md)

- [Apartment hardware test kit](docs/APARTMENT_TEST_KIT.md)

- [Native Zigbee soak procedure](docs/ZIGBEE_SOAK.md)

- [Native Z-Wave acceptance procedure](docs/ZWAVE_ACCEPTANCE.md)

- [Capability compatibility policy](docs/capability-compatibility.md)

Matter uses an explicit production trust store. Before enabling it, install the
pinned and validated attestation roots with:

```bash
make matter-trust
```

Hardware acceptance documents are repeatable test procedures, not promises of
support. Update the compatibility matrix only after the relevant procedure
passes on representative physical hardware.

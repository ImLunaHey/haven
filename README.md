# Haven

Haven is a local-first smart-home platform that models the physical home rather than exposing protocol entities. It is a Rust/Axum service with a typed event and capability model, PostgreSQL persistence schema, smooth simulation, realtime WebSockets, REST controls, automations and scenes, paired with a responsive React interface.

## Run locally

```bash
cp .env.example .env
docker compose up -d postgres mqtt
cd backend && DATABASE_URL=postgres://haven:haven@localhost:5432/haven cargo run
cd frontend && npm run dev -- --host 0.0.0.0
```

Open `http://localhost:5173`. Vite proxies `/api` and realtime WebSockets to the backend, so the same frontend address works over LAN and Tailscale. Both processes bind to `0.0.0.0`.

The backend starts in resilient in-memory mode when PostgreSQL is unavailable and reports `database: degraded` from `/api/health`; with `DATABASE_URL` configured it automatically applies the migrations in `backend/migrations`.

## Architecture

Every change follows one path:

```text
Integration (simulator today, MQTT/Zigbee2MQTT next)
  → typed DeviceEvent
  → central state engine
  → history + automation evaluation
  → broadcast event bus
  → WebSocket
  → React capability UI
```

The UI never branches on Zigbee, Matter, BLE, or MQTT. An adapter only needs to translate its protocol payload into a typed `DeviceEvent`.

## API

Implemented endpoints include health, home/room/device reads, capability commands, range-filtered history, automations/manual runs, scenes/activation, and `/api/realtime`. See `backend/src/main.rs` for the concise route table.

## Current integration boundary

Simulation uses the exact same `apply_event` route as commands and automation actions. MQTT configuration is reserved in `.env.example`; the next adapter should implement message ingestion and normalize Zigbee2MQTT properties to core capability kinds before publishing them. Protocol metadata belongs in the `devices.metadata` JSONB debug field, never in normal UI state.

# Haven adapter API

Haven adapters are small protocol drivers, not separate home-automation services. They translate a transport into typed Haven capabilities and use the same event, persistence, history, automation and realtime pipeline as built-in integrations.

## Enable the API

Add a random token of at least 24 characters to `haven.toml`. This section hot reloads with the rest of the file.

```toml
[adapters]
enabled = true
tokens = ["replace-with-a-long-random-token"]
```

Do not commit a real token. Give each deployed driver its own token so it can be rotated independently.

## Publish observations

Send `POST /api/integrations/events` with `X-Haven-Adapter-Token`. The first event appears in Settings as a discovered device. After the user assigns it to a room, later events update the claimed device immediately.

```json
{
  "adapter": "modbus-local",
  "protocol": "modbus",
  "address": "10.0.0.42:1",
  "name": "Hot water cylinder",
  "observations": [
    {
      "kind": "temperature",
      "value": 54.2,
      "unit": "°C"
    },
    {
      "kind": "switch",
      "value": false,
      "writable": true
    }
  ]
}
```

Values must be JSON numbers, booleans or strings matching the capability's type. Drivers should publish stable `adapter` and `address` values because the pair is the device identity.

## Receive commands

Writable drivers connect to `GET /api/integrations/commands` as a WebSocket using `Authorization: Bearer TOKEN`. Commands are JSON messages:

```json
{
  "command_id": "fd3fe37d-7c51-4f7c-bfea-2ca9a10113af",
  "adapter": "modbus-local",
  "address": "10.0.0.42:1",
  "capability": "switch",
  "value": true,
  "timestamp": "2026-08-08T20:00:00Z"
}
```

Ignore messages for another adapter. Apply the command to the device, then publish the resulting observation through the event endpoint. Haven deliberately does not fake success before the driver reports the real state.

## Limits and behavior

- A request may contain up to 128 observations.
- Names, addresses, units, options and text values have bounded lengths.
- Non-finite numeric values are rejected.
- A disconnected writable adapter returns `503 Service Unavailable` instead of pretending the command ran.
- Protocol names remain in advanced metadata only; normal UI is capability-driven.

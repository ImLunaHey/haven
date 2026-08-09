# Haven documentation site

The documentation site is a separate static React/Vite application. It uses Tailwind CSS and TanStack Table 9, binds to `0.0.0.0:5174`, follows the system appearance by default and has a real neutral dark theme.

```bash
npm install
npm run dev
```

Open `http://localhost:5174`. The same port is available over LAN and Tailscale while the dev server is running.

## Compatibility catalogue

`npm run sync:integrations` refreshes `src/data/homeAssistantIntegrations.json` from Home Assistant's official `integrations.json`. The generated file keeps exactly two fields per entry: `domain` and `name`. Installation counts, percentages, ranks and analytics data are neither fetched nor stored. Home Assistant-only deployment machinery such as Supervisor (`hassio`) is explicitly excluded by the generator rather than shown as a Haven feature gap.

Haven classifications live in `src/data/supportOverrides.ts`. An integration omitted from that file is shown as **Not supported**. Do not derive a positive status from a capability name or shared transport. Use:

- **Supported** only for the implemented and verified boundary described in the row.
- **Partial** when useful native behavior works but a named gap remains.
- **Protocol path** when a device may work through MQTT, BTHome, Zigbee or Z-Wave but the named vendor integration is absent.
- **Not applicable** only for Home Assistant-specific packaging or architecture.

## Validation

```bash
npm run lint
npm run test
npm run build
```

The tests cover every UI component, route, theme behavior, filtering, TanStack sorting/pagination, empty states and the generated catalogue invariant that no installation statistics are retained.

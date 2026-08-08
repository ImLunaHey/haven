# Haven compatibility matrix

This file is the source of truth for what Haven supports today. “Modelled” means Haven can represent the feature without leaking protocol details into the UI. “Working” means an end-to-end transport or product feature is implemented and tested. A modelled feature is not presented as hardware support until a real adapter can ingest and control it.

The Home Assistant comparison tracks its current developer documentation and integration catalogue. Home Assistant has more than a thousand vendor integrations; matching that catalogue is a long-running compatibility programme, not a single release task.

Legend: ✅ working · 🟡 partially working/modelled · ❌ not implemented · N/A not applicable

## Sensors and binary sensors

| Capability family | Haven model | Haven transports | Home Assistant |
| --- | --- | --- | --- |
| Temperature, humidity, dew point, pressure, illuminance | ✅ | Simulation ✅ · BTHome ✅ · Zigbee/Matter mappings 🟡 | ✅ |
| Air quality, AQI, CO₂, CO, VOC, PM1/2.5/4/10, radon, ozone, NO/NO₂/N₂O/SO₂ | ✅ | BTHome CO₂/VOC/PM2.5/PM10 ✅ · other adapters 🟡 | ✅ |
| Power, apparent/reactive power, current, voltage, frequency, power factor | ✅ | Simulation/BTHome common values ✅ · Zigbee/Matter mappings 🟡 | ✅ |
| Energy, energy storage/distance, gas, water, volume/storage/flow | ✅ | BTHome common values ✅ · Zigbee/Matter mappings 🟡 | ✅ |
| Battery, conductivity, data rate/size, distance, duration, irradiance, monetary, pH, precipitation, signal, sound, speed, weight, wind | ✅ | BTHome applicable values ✅ · other adapters 🟡 | ✅ |
| Date, timestamp, uptime, enum and text values | ✅ | BTHome timestamp/text ✅ · other adapters 🟡 | ✅ |
| Battery low/charging, cold/heat, connectivity, door/window/garage/opening | ✅ | BTHome ✅ · Zigbee mappings 🟡 | ✅ |
| Gas, moisture, motion, occupancy, presence, smoke, sound and vibration detection | ✅ | BTHome ✅ · Zigbee/Matter mappings 🟡 | ✅ |
| Lock, moving, plug, power, problem, running, safety and tamper state | ✅ | BTHome ✅ · Zigbee/Matter mappings 🟡 | ✅ |

Haven’s typed capability enum covers every current Home Assistant sensor device class and binary-sensor device class documented in [Sensor entity](https://developers.home-assistant.io/docs/core/entity/sensor/) and [Binary sensor entity](https://developers.home-assistant.io/docs/core/entity/binary-sensor/). Unit validation and automatic unit conversion are still incomplete.

## Device domains

| Domain | Haven | Home Assistant | Notes |
| --- | --- | --- | --- |
| Sensor / binary sensor | ✅ | ✅ | Typed values, history and realtime state |
| Switch / light / fan | ✅ | ✅ | Power and brightness controls; advanced colour/effects/fan modes pending |
| Lock | 🟡 | ✅ | State model exists; lock-code management and a dedicated UI are pending |
| Climate | 🟡 | ✅ | Current/target temperature works; HVAC modes, presets and humidity control pending |
| Media player | 🟡 | ✅ | Model placeholder only; playback, source and volume controls pending |
| Cover / valve | ❌ | ✅ | Position, tilt and open/close model pending |
| Alarm control panel / siren | ❌ | ✅ | Pending security domain |
| Camera / image | ❌ | ✅ | Pending local stream and snapshot pipeline |
| Button / event | 🟡 | ✅ | BTHome button events decode; automation trigger/editor integration pending |
| Number / select / text | 🟡 | ✅ | Values/options are modelled; generic controls pending |
| Humidifier / water heater | ❌ | ✅ | Pending dedicated operating modes |
| Vacuum / lawn mower | ❌ | ✅ | Pending activity, dock and job state models |
| Device tracker / person / zone | 🟡 | ✅ | Household presence context exists; geofencing and identity pending |
| Remote / update | ❌ | ✅ | Pending command and firmware-update models |
| Weather | 🟡 | ✅ | Individual weather sensors work; forecast entity model pending |
| Calendar / todo / conversation / voice assist | ❌ | ✅ | Outside the current device-control vertical slice |

## Integrations and transports

| Integration | Haven | Home Assistant | Haven status |
| --- | --- | --- | --- |
| Simulation | ✅ | N/A | Full event/state/history/automation path |
| Native Bluetooth scanner | ✅ | ✅ | Local adapter discovery and hot-reloaded configuration |
| BTHome v2 unencrypted advertisements | ✅ | ✅ | Full current sensor/binary object table and room onboarding |
| BTHome encryption | ✅ | ✅ | Hot-reloaded per-device keys, AES-CCM authentication, counter replay protection and plaintext downgrade rejection |
| Active BLE devices | ❌ | ✅ | GATT connection pool and per-device codecs pending |
| Remote Bluetooth proxies | ❌ | ✅ | Scanner abstraction supports a future network source |
| MQTT | 🟡 | ✅ | Hot-reloaded broker session works; general Home Assistant MQTT discovery schema pending |
| Zigbee2MQTT | 🟡 | ✅ through MQTT | Sensor discovery/state ingestion, room onboarding and light/switch commands are implemented; live-broker hardware verification pending |
| Native Zigbee coordinator | 🟡 | ✅ through ZHA | ZCL mappings/config exist; coordinator network stack, pairing and backups pending |
| Matter | 🟡 | ✅ | Cluster mappings/config exist; controller commissioning/session transport pending |
| Thread | ❌ | ✅ | Border-router discovery and credentials pending |
| Z-Wave | ❌ | ✅ | No controller adapter yet |
| HomeKit Controller | ❌ | ✅ | No HAP controller yet |
| Vendor/cloud integrations | ❌ | ✅, extensive | Haven prioritises local standard protocols; adapters remain pluggable |

Home Assistant’s own [Matter documentation](https://www.home-assistant.io/integrations/matter/) uses a separate Matter controller service, while its [ZHA integration](https://www.home-assistant.io/integrations/zha/) builds on zigpy and device-specific quirks. Haven will keep one Rust application where practical, but may use a narrowly scoped controller process when a mature protocol stack makes that safer than reimplementing a security-critical standard.

## Platform features

| Feature | Haven | Home Assistant | Gap |
| --- | --- | --- | --- |
| Homes, areas, rooms, devices, capabilities | ✅ | ✅ | Area management UI pending |
| Current state/event bus/realtime API | ✅ | ✅ | Availability events need more transports |
| PostgreSQL persistence and restart snapshots | ✅ | ✅ | Home state, rules, runs, notifications, activity and household context are checkpointed; full live-Postgres recovery test remains environment-dependent |
| Raw and aggregated history ranges | ✅ | ✅ | PostgreSQL serves bounded 5-minute/30-minute/2-hour/daily buckets; resilient memory mode applies the same aggregation |
| Scenes | ✅ | ✅ | Create/edit scene UI pending |
| Automations | ✅ | ✅ | Typed change/threshold/boolean/time/manual triggers, comparison/occupancy/time/mode conditions, device/scene/notification/delay/log actions, async runs, partial-failure records and loop guard |
| Time schedules | ✅ | ✅ | Scheduled automations have CRUD UI/API and restart-safe daily reservations; hot-reloaded config routines remain intentionally read-only |
| Notifications/activity | ✅ | ✅ | External/mobile push pending |
| Dashboards | 🟡 | ✅ | Curated responsive UI works; user-custom dashboards pending |
| Users/auth/permissions | ❌ | ✅ | Local accounts, sessions and roles pending |
| Backups/restore | ❌ | ✅ | PostgreSQL/config/radio backup bundle pending |
| Voice assistants | ❌ | ✅ | Pending |
| Add-on/plugin ecosystem | ❌ | ✅ | Stable adapter SDK pending |

## Maintenance rule

When adding support, update this matrix in the same semantic commit. A transport is only marked ✅ after it has an end-to-end test or has been exercised with real hardware. Protocol-specific names remain confined to integration metadata and advanced diagnostics.

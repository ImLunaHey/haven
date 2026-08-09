# Capability compatibility

Haven's capability vocabulary follows the current Home Assistant sensor and
binary-sensor device classes while remaining independent of Home Assistant
entity IDs. The compatibility baseline is:

- [Home Assistant sensor device classes](https://developers.home-assistant.io/docs/core/entity/sensor/)
- [Home Assistant binary sensor device classes](https://developers.home-assistant.io/docs/core/entity/binary-sensor/)
- [Zigbee Home Automation device platforms](https://www.home-assistant.io/integrations/zha/)
- [Matter integration requirements](https://www.home-assistant.io/integrations/matter/)
- [Bluetooth integration architecture](https://www.home-assistant.io/integrations/bluetooth/)

The core model includes every documented numeric sensor class: climate,
humidity, air quality and pollutants, electrical measurements, energy and
storage, gas and water, environmental/weather measurements, distance, area,
volume, weight, data measurements, timestamps, enumerations, and monetary
values. It also includes every documented binary class: battery, charging,
connectivity, doors/windows/openings, gas/CO/smoke, heat/cold, light, locks,
moisture, motion/movement/occupancy/presence, plugs/power, problems, running,
safety, sound, tamper, updates, and vibration.

CapabilityStateClass distinguishes measurements, angles, totals, and
monotonically increasing totals so persistence and aggregation can make the
same important distinction as Home Assistant long-term statistics.

## Native protocol direction

Zigbee2MQTT remains optional. The native EFR32 adapter receives standard Zigbee
ZCL reports and sends On/Off and Level commands directly over ASHv2/EZSP.
Native adapters also normalise Matter cluster attributes and BTHome v2
advertisement objects into the core model. The protocol boundary lives in
backend/src/integrations.rs; manufacturer-specific handlers can extend it
without changing normal UI code.

The implemented coordinator target is Silicon Labs EmberZNet/EFR32. Texas
Instruments ZNP remains a future transport. Normal startup resumes the radio's
existing network. A separate owner-only, two-step action can intentionally
replace it with fresh random network credentials; config reloads and service
restarts never trigger formation. Matter requires fabric persistence and a
Thread border router for Thread devices. Bluetooth uses the host's adapter and
supports passive BTHome observations before connected GATT device profiles.

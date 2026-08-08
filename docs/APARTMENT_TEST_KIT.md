# Apartment hardware test kit

This plan is deliberately portable. It exercises Haven in the apartment now,
but avoids expensive fixed wiring that may be wrong for a house purchased in
the next 6–12 months.

## Use what is already there

- Run Haven, PostgreSQL, Mosquitto and (temporarily) Zigbee2MQTT on the
  always-on storage or Jellyfin server. Do not buy a dedicated mini PC yet.
- Keep the Apple TV, PS5 and UniFi gateway/switch/AP on normal power. They need
  software adapters, not replacement hardware.
- Put the coordinator on a central UniFi PoE port rather than beside a metal
  server chassis. Radio placement matters more than server placement.
- Treat the desk as an Office context even though it shares the bedroom. That
  lets presence and lighting rules behave differently without pretending the
  apartment has another physical room.

## Buy first

| Quantity | Product class | Suggested product | Placement and test |
| ---: | --- | --- | --- |
| 1 | PoE Zigbee + Thread coordinator | SMLIGHT SLZB-MR1 | Central ceiling/wall location. Use its Zigbee radio with Zigbee2MQTT now; reserve the second radio for Haven's native Thread work. |
| 4 | Native Bluetooth temperature/humidity sensor | Shelly BLU H&T | Lounge/kitchen, bedroom/office, bathroom and laundry. These are BTHome devices and exercise Haven's native scanner without MQTT. |
| 2 | Native Bluetooth motion sensor | Shelly BLU Motion | Combined lounge/kitchen and bathroom. Use motion as an input to automatic lighting and ventilation, not as a manual dashboard control. |
| 1 | Native Bluetooth contact sensor | Shelly BLU Door/Window | Front door. It also supplies illuminance and tilt data. |
| 2 | Native Bluetooth scene button | Shelly BLU Button1 | Bedside and desk/entry. Buttons are overrides and scene triggers, not the primary way the home should operate. |
| 3 | Zigbee energy-monitoring plug | IKEA INSPELNING (UK model) | A floor/desk lamp, a portable fan or dehumidifier, and the washing machine for monitoring only. |
| 3 | Zigbee leak sensor | Aqara Water Leak Sensor E1/T1 | Behind the washing machine, under the kitchen sink and at the highest-risk bathroom location. |
| 1 | Zigbee air-quality sensor | IKEA VINDSTYRKA | Lounge/kitchen. Supplies PM2.5, VOC index, temperature and humidity. |
| 1–2 | Zigbee dimmable bulb | A model explicitly listed by Zigbee2MQTT and matching the lamp fitting | Floor/desk lamps only. Avoid replacing rental ceiling wiring. Check the exact model number: IKEA's newer KAJPLATS range is Matter, not the older Zigbee line. |

If the Haven host has no working Bluetooth adapter, add one Linux-supported USB
Bluetooth 5 adapter. Test the host's existing radio first; a central host should
hear Shelly's advertised indoor range in a typical apartment. Do not buy a
Shelly Bluetooth gateway for Haven—the current native path listens directly.

## Why this mix

The BTHome devices work through Haven's native Bluetooth event pipeline today.
BTHome is an advertisement format for sensor readings and button events, not a
general actuator-control transport. The Zigbee plugs and bulbs therefore
provide the real command path needed to test scenes and automation actions.

Haven's Zigbee2MQTT normalization exists, but the native Zigbee coordinator
network stack is not complete. Zigbee2MQTT is a temporary radio driver, not a
permanent architectural dependency: the SLZB-MR1 and end devices can be reused
when Haven takes over pairing, network state and backups directly.

## Apartment automations to prove

1. **Bathroom ventilation:** humidity rises above 70% → fan/dehumidifier plug
   on; humidity stays below 60% → off. Add a maximum run time and manual
   override.
2. **Laundry finished:** washing-machine power remains below a small threshold
   after an active cycle → notify. The plug is monitoring-only; never use an
   automation to interrupt a cycle.
3. **Adaptive evening:** lounge presence + low illuminance + after sunset →
   warm lamps on at a restrained brightness. No motion for a grace period →
   lights off.
4. **Desk context:** office motion during working hours → desk lamp and a work
   climate target; prolonged absence → restore the bedroom state.
5. **Media context:** Apple TV or PS5 activity → Movie Night scene. This starts
   with a manual event in Haven and becomes automatic when their software
   adapters land.
6. **Leak response:** any leak sensor becomes wet → persistent notification,
   repeat alert and light signal. Do not automate mains isolation without
   purpose-built rated hardware.
7. **Away mode:** front door closes and presence clears after a grace period →
   turn off non-essential lights and notify on unexpected motion.

## Do not buy yet

- Smart wall switches, in-wall relays, radiator valves, locks, blinds or a
  wired alarm panel. Choose these after the house, circuit layout, heating
  system and door hardware are known.
- A DIRIGERA, Aqara, Hue or other vendor hub. The point of this test is direct
  BTHome plus your own Zigbee coordinator.
- Matter-over-Thread-only devices for the first hardware test. Haven models
  Matter clusters but commissioning/session transport is still pending.
- A smart plug intended to hard-cut the PS5, Apple TV, storage server, Jellyfin
  server, UniFi gateway/switch/AP or a washing machine mid-cycle. Monitor those
  loads; shut them down through their own APIs and operating systems.

## Apple TV and Thread

An Apple TV does not automatically mean the apartment already has the right
Thread border router. Apple documents Thread support for Apple TV 4K
(2nd generation) and the Apple TV 4K (3rd generation) Wi-Fi + Ethernet model.
Keep it for Apple Home interoperability, but do not make Haven's future Thread
transport depend on Apple's private controller state; the coordinator's second
radio gives Haven an independent local path.

## House migration

Move every sensor, button, plug, bulb, leak detector and the PoE coordinator.
After surveying the house, add mains-powered Zigbee routers first, then fixed
switches/relays, heating zones, smoke/CO alarms, locks, blinds and energy
metering. Build the permanent automations around occupancy, daylight, indoor
air quality, tariffs and appliance state rather than around dashboard toggles.

See [the compatibility matrix](../SUPPORT.md) before buying a new device family.
A capability being modelled is not the same as a working hardware transport.

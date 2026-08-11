# Apartment hardware plan

This is a portable test installation for the next 6–12 months, not a miniature version of the eventual house. It prioritises automatic behavior, leak/air/climate evidence and reusable radio hardware. It deliberately avoids locks, heating controls and fixed wiring until the new property is surveyed.

## The short answer

Buy the native sensor kit first. Add the Zigbee lane only when you are ready to test physical actions such as lights and a bathroom fan.

### Phase 1 — works with Haven directly today

| Qty | Buy | Put it here | What it proves |
| ---: | --- | --- | --- |
| 5 | Shelly BLU H&T | Lounge/kitchen, bed zone, desk zone, bathroom, laundry | Native encrypted BTHome temperature/humidity, history, room comfort and the bathroom humidity automation |
| 3 | Shelly BLU Motion | Lounge/kitchen, bathroom, bedroom doorway | Motion-triggered routines and away evidence |
| 1 | Shelly BLU Door/Window | Front door | Contact, illuminance and tilt events for arrival/away logic |
| 2 | Shelly BLU Button1 | Bedside and desk/entry | Good Night, work-mode and emergency overrides |
| 1 optional | Shelly BLU H&T | Sheltered balcony/window exterior | A real outside comparison for ventilation suggestions |

The [Shelly BLU H&T](https://www.shelly.com/products/shelly-blu-h-t-black) publishes BTHome temperature and humidity, supports AES-CCM encryption, uses a CR2032 and is rated IP54. Shelly quotes up to 10 m indoor range depending on construction. The [BLU Door/Window](https://www.shelly.com/products/shelly-blu-door-window-black) also reports illuminance and tilt. These devices need no vendor hub when Haven can hear their advertisements directly.

Start with one H&T and one Motion before ordering the rest. Confirm that the Haven host sees both from their intended locations. Bluetooth advertisements are not a mesh; five good sensors are useless if the server is in a metal rack at the far end of the flat.

### Phase 2 — reusable coordinator and direct Zigbee testing

| Qty | Buy | Put it here | What it proves |
| ---: | --- | --- | --- |
| 1 | SMLIGHT SLZB-MR1 | Central, high, clear of the rack; PoE from the UniFi switch | A reusable dual-radio Zigbee/Thread foundation |
| 2 | IKEA INSPELNING UK smart/energy plug | Floor/desk lamp and a fan or dehumidifier that safely resumes after power loss | Real command, power and energy flow through automations |
| 1 | IKEA INSPELNING UK smart/energy plug | Washing machine, monitoring only | Cycle-finished detection; never automate its relay |
| 3 | Aqara Water Leak Sensor E1/T1, exact Z2M-supported model | Washing machine, kitchen sink, bathroom risk point | Persistent safety alerts and repeated-event handling |
| 1 | IKEA VINDSTYRKA, exact Zigbee model | Lounge/kitchen | PM2.5/VOC-driven ventilation and air-quality history |
| 1–2 optional | A bulb whose exact model is listed by Zigbee2MQTT | Floor and desk lamps only | Brightness, scenes and adaptive evening light |

The [SLZB-MR1](https://smlight.tech/global/slzb-mr1) has separate CC2652P7 and EFR32MG21 radios, Ethernet/USB, 802.3af PoE and simultaneous Zigbee/Thread capability. Haven's native driver targets its EFR32 radio directly over ASHv2/EZSP. Native network formation, checksummed recovery export/restore, safe restart/resume, pairing, endpoint interview, cluster binding/reporting, standard sensor reports, On/Off/Level commands and validated OTA offers are implemented and software-tested. Download the recovery copy from Settings immediately after formation and keep it offline. Start with one plug and one sensor because the driver still needs real-hardware verification and manufacturer quirks; only upload an OTA image published for the exact model. Never run Haven and another coordinator application against one radio concurrently.

IKEA currently lists INSPELNING at a low UK price and documents energy monitoring. Verify the label and model before buying because IKEA is replacing much of its range. Its new [KAJPLATS bulbs use Matter over Thread](https://www.ikea.com/gb/en/product-guides/ikea-home-smart-system/matter-smart-home-systems-pub7ab815e0/), so do not assume a current IKEA bulb is Zigbee.

### Phase 3 — one-device Matter acceptance test

| Qty | Buy | Put it here | What it proves |
| ---: | --- | --- | --- |
| 1 | [Eve Energy UK with Matter](https://www.evehome.com/en/eve-energy), exact Matter-labelled model | Desk lamp or another non-essential load | Apple Home multi-admin sharing, Haven's production attestation, secure CASE session, Thread subscription recovery, on/off commands and energy telemetry when exposed by the device |

Haven now has a native Matter controller: persistent fabric state, production attestation roots, IP and BLE commissioning, Thread/Wi-Fi credential provisioning, typed attribute subscriptions and writable capability commands are implemented. This is still an acceptance purchase, not permission to replace the apartment with one unverified family. Add the plug to Apple Home first, place it in commissioning mode for another ecosystem, then enter the new pairing code in Haven. This reuses the Apple TV's Thread network without extracting Apple's operational dataset. Keep the Zigbee washing-machine monitor separate; the Matter plug is a controllable test load.

Haven's automatic Thread discovery currently sees three Apple border-router advertisements on the apartment's `MyHome632578172` mesh, so no additional border router is required for the current GRILLPLATS test. The Network page reports the live border-agent topology without a manual refresh. Haven can also provision a new Thread device directly when an operational dataset is configured, but multi-admin remains the correct route into the Apple-owned mesh because Apple does not export its dataset.

### Phase 4 — optional Z-Wave acceptance, not an apartment rollout

Do not buy a roomful of Z-Wave devices for this apartment. If you want to certify Haven's new direct controller lane before the move, buy one **UK/EU 868 MHz 700- or 800-series USB controller** plus one region-matched S2/SmartStart mains plug with energy metering and one S2 leak or contact sensor. Check the exact SKU and frequency on the label before ordering; North American 908 MHz products are incompatible and must not be imported as substitutes.

Attach the radio to the Haven host, enable Z-Wave in Settings, download an NVM backup, then follow [`ZWAVE_ACCEPTANCE.md`](ZWAVE_ACCEPTANCE.md). Haven owns the serial port and supervises its bundled driver directly; it does not require Z-Wave JS UI, MQTT or Home Assistant. Keep this as a small acceptance lane until inclusion, secure commands, restart recovery, healing and backup/restore pass with the actual controller. Those portable test devices can move to the house, but choose fixed switches, locks and heating devices only after surveying the property.

## Use the hardware you already own

- Run Haven, PostgreSQL and Mosquitto on the storage or Jellyfin server. Native Zigbee does not require Zigbee2MQTT. Do not buy a dedicated mini PC yet.
- Do not power-cycle the Apple TV, PS5, storage server, Jellyfin server, UniFi gateway, switch or AP with a controllable plug. Their normal shutdown and activity state belong in software adapters.
- Treat the desk as an Office room inside the Bedroom area. Separate sensors let automations distinguish working at the desk from sleeping without pretending there is another physical wall.
- Keep the SLZB-MR1 on a normal trusted-infrastructure or dedicated automation VLAN that the Haven host can reach. Zigbee end devices are not IP clients and do not belong on the Wi-Fi IoT VLAN.
- Give the coordinator and Haven host DHCP reservations. Permit the frontend/API ports only where intended; Tailscale remains the remote-access path.
- Haven polls the apartment's UniFi Network console with a dedicated local account. Active PoE ports feed device and room energy using their reconciled client names; they remain implementation-level loads rather than cluttering Devices. Because `poe_power` is not in Ubiquiti's supported Integration API, expect compatibility checks after Network updates and never use your primary UniFi administrator account.
- Map only personal mobile devices—not stationary computers—to household members under `[[household.members]]`. Haven now fuses the phone's live UniFi client identity with room sensors, tolerates normal Wi-Fi sleep, and pauses Away inference if the controller is unavailable. This is local presence evidence, not invasive location history.

The apartment's Apple Home installation is already advertising three standards-compliant Thread border agents, and Haven displays all three automatically in Network. Apple lists the Apple TV 4K 2nd generation and the 3rd-generation Wi-Fi + Ethernet model as [Thread-capable border routers](https://support.apple.com/en-ie/102078). Do not buy another Apple hub for Haven: use Apple Home multi-admin for the first Matter test, while the SLZB-MR1's second radio remains an independent future Thread path.

## Automations this kit should prove

1. **Bathroom ventilation** — humidity above 70% for a short confirmation period turns on the fan/dehumidifier plug; below 60% turns it off; a maximum runtime prevents a stuck sensor from running it forever.
2. **Laundry finished** — washing-machine power falls below the learned idle threshold after a sustained active cycle, then Haven notifies you. The relay stays administratively disabled.
3. **Adaptive evening** — lounge motion, low illuminance and evening context set warm restrained lamp levels; absence after a grace period turns them off.
4. **Desk routine** — desk-zone activity during work hours prepares lighting and comfort; prolonged absence restores the bedroom state.
5. **Outside-air suggestion** — when lounge temperature is high and outside is at least 2°C cooler, Haven suggests opening windows instead of blindly running equipment.
6. **Leak response** — any leak event creates a persistent high-priority alert, repeats until acknowledged and turns on a visible signal. Do not automate mains water isolation with an unrated valve.
7. **Away confidence** — the trusted phone leaves, room activity clears and both grace periods expire; non-essential lights turn off and unexpected later motion raises an alert. A UniFi outage must leave confidence unknown rather than falsely mark the home empty.
8. **Good Night** — the bedside button is only an override; the normal trigger is bedtime context plus inactivity. It turns off living-area lights and reports anything that could not be secured.

PIR motion is activity evidence, not reliable “someone is still sitting here” presence. Do not make a desk monitor or bathroom fan shut off immediately when a BLU Motion clears. Use grace periods and supporting evidence until Haven has a verified mmWave adapter.

## Do not buy for this apartment

- Fixed wall switches, in-wall relays, radiator valves, smart locks, blind motors, a wired alarm panel or a whole-home energy meter. The house wiring, neutral availability, heating system, consumer unit and door hardware determine those choices.
- DIRIGERA, Hue Bridge, Aqara Hub or a Shelly BLU Gateway solely for Haven. The native BTHome sensors talk directly to the Haven host; Zigbee uses the open coordinator.
- A roomful of Matter-over-Thread bulbs or sensors before the single-device acceptance test passes. Haven supports commissioning and secure sessions, but real products still need per-model certification, subscription-recovery and command testing.
- A large Z-Wave mesh before one region-correct controller, one mains device and one battery sensor complete the acceptance checklist. Never buy a controller or device for the wrong radio region.
- Another UniFi Protect camera solely for Haven. The existing G5 Flex already has local live preview, Network/PoE identity, event timelines, retained thumbnail/clip playback and person-detection automation triggers. Add cameras only where they serve a real security need. Talkback remains unsupported, and the dedicated controller account must be granted Protect management permission before Haven can switch the current camera to detection-only recording.
- Smart power control for the PS5, Apple TV, servers or network. Presence/playback and graceful shutdown are software integration tasks, not relay tasks.
- Cheap mains relays of uncertain certification. Anything inside a wall or consumer unit should be selected for the final property and installed by a qualified electrician.

## Expected purchase sequence

1. One BLU H&T and one BLU Motion; verify native discovery, room claiming, encrypted updates and range.
2. Complete the Phase 1 sensor/button set only after that range test.
3. Buy the SLZB-MR1, one INSPELNING and one leak sensor. Give the EFR32 radio exclusively to Haven, create the network from Settings, then run a one-week native Zigbee soak test before expanding.
4. Add one Matter-labelled Eve Energy through Apple Home multi-admin. Verify live state, command acknowledgement, restart recovery and at least 48 hours of stable subscriptions before trying another Matter model.
5. Optionally certify native Z-Wave with only the three-item Phase 4 kit; this is not required for the apartment plan.
6. Add the remaining plugs/leak sensors and VINDSTYRKA after automations have sensible debounce, cooldown and failure behavior.
7. Stop. Learn from the apartment for at least a month before buying another device family.

Before installing movie-lighting routines, add the apartment latitude and longitude under `[household]` in `haven.toml`, then create real Movie Night and attention scenes after the first controllable lamps are paired. The config hot-reloads. Haven can then dim only after local sunset, capture the exact existing light state, restore it when Apple TV/Jellyfin playback stops, and pause playback when the balcony camera reports a person. No simulated light is substituted when those prerequisites are absent.

## Move-to-house plan

Move every battery sensor, button, plug, lamp and the PoE coordinator. Before permanent purchases, record the heating type and zones, every switch back-box and neutral, blind/curtain mechanics, lock and door geometry, alarm wiring, water stopcock, consumer-unit spare ways, camera cable routes and where the network rack will live.

Build the house in this order:

1. UniFi/PoE coverage, UPS and coordinator placement.
2. Safety and evidence: smoke/CO, leaks, doors, indoor air quality and energy monitoring.
3. Mains-powered mesh routers and portable lighting.
4. Heating and hot-water control with manual fallback.
5. Fixed lighting/blinds and only then locks, gates and water isolation.

Review [SUPPORT.md](../SUPPORT.md) before every new protocol family. A typed capability or adapter SDK is not the same thing as a verified native controller.

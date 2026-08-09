# Native Zigbee hardware verification

Haven's protocol and state-path tests do not prove that a particular coordinator firmware, cable, network path, or end device is reliable. Run this check after connecting the EFR32 radio and pairing at least one reporting sensor plus one controllable device.

```sh
scripts/zigbee-soak.sh http://localhost:8080 86400 30 | tee zigbee-soak.jsonl
```

The arguments are API base URL, duration in seconds, and sample interval. A successful run requires:

- the controller finishes `ready` or `commissioning`;
- at least one real attribute report arrives during the window;
- no reconnect/error sample occurs;
- no additional controller restart is observed.

Before expanding the mesh, also verify from the normal UI that a light command returns through the event pipeline, a sensor changes history in realtime, an automation reacts, the network recovery file downloads, and a vendor-approved OTA image completes on a sacrificial device. Keep the JSONL report with the coordinator and firmware versions used.

The current apartment has no SLZB/EFR32 radio in the live UniFi inventory and native Zigbee is disabled in `haven.toml`, so a real soak result cannot be recorded yet.

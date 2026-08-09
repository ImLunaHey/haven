# Native Z-Wave hardware acceptance

This checklist turns Haven's software-tested controller into an honest hardware result. Run it with a region-correct UK/EU radio, one mains-powered S2/SmartStart device and one battery device. Do not run another controller application against the same serial port.

## Prerequisites

1. Install the bundled driver with `cd zwave-driver && pnpm install`.
2. Attach the controller and identify its stable `/dev/serial/by-id/...` path where available.
3. Open Settings → Integrations → Z-Wave, select that path and enable the controller. Haven generates six distinct security keys locally and never returns them through the API.
4. Wait for the controller status to become ready. Confirm `/api/health` reports the Z-Wave integration as ready and contains no secret material.
5. Create and download the first controller backup. Store it offline with the private Haven configuration.

## Secure inclusion and state

- Add the mains device using its SmartStart QR code. If classic inclusion is required, enter the requested five-digit DSK fragment only after comparing it with the physical label.
- Confirm the node reports the expected S2 security class. An unsecure fallback is a failed test unless the device itself is intentionally unsecure.
- Assign the device to a real room. Verify its switch, power and energy capabilities appear without protocol-specific names in the normal UI.
- Change the device physically and confirm the event, current state, history and UI update without a refresh.
- Send a command from Haven and confirm the physical device changes, then reports the resulting state through the same event pipeline.
- Include the battery sensor, trigger it physically and verify sleep/wake behavior does not create false unavailable alerts.

## Automation and recovery

- Create an automation from the sensor to the mains device. Verify cooldown and loop protection prevent repeated self-triggering.
- Restart Haven while both devices are included. The same Home ID, node IDs and room assignments must return without re-inclusion.
- Move the mains device, run network healing, and confirm the operation reports completion without blocking realtime state.
- Disconnect the controller briefly. Haven must report degraded availability, reconnect automatically and recover state without inventing values.

## Backup and restore

Create a fresh NVM backup after inclusion and export it. Check that the download is non-empty and that Settings shows the matching checksum and timestamp.

Only test restore with a spare compatible controller or when you have deliberately accepted loss of the test network. Restore requires an explicit confirmation phrase. After restore, verify the controller identity and both nodes before issuing commands. Never use a production household mesh as the first restore experiment.

## Acceptance result

Run the setup for at least 24 hours with normal device traffic. Record the controller model, firmware, radio region, each device manufacturer/model, granted security class, mapped capabilities, restart count and any driver error. Haven's Z-Wave row in `SUPPORT.md` should become fully supported only after this checklist passes on representative physical hardware; compilation or a virtual driver alone is not sufficient.

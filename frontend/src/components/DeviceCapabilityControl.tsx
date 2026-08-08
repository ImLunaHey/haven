import { LockKeyhole, LockKeyholeOpen, Power } from "lucide-react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device } from "../types";

export default function DeviceCapabilityControl({
  device,
  capability,
}: {
  device: Device;
  capability: Capability;
}) {
  const command = useDeviceCommand();
  const send = (value: Capability["value"]) =>
    command.mutate({
      deviceId: device.id,
      capabilityId: capability.id,
      value,
    });
  const disabled = command.isPending || !device.available;

  if (
    typeof capability.value === "number" &&
    ["cover_position", "cover_tilt", "valve_position", "fan_percentage"].includes(
      capability.kind,
    )
  ) {
    return (
      <label className="position-control">
        <input
          aria-label={`${device.name} ${capability.name}`}
          type="range"
          min="0"
          max="100"
          value={capability.value}
          disabled={disabled}
          onChange={(event) => send(Number(event.target.value))}
        />
        <output>{Math.round(capability.value)}%</output>
      </label>
    );
  }

  if (typeof capability.value === "string" && capability.options?.length) {
    return (
      <select
        className="device-select"
        aria-label={`${device.name} ${capability.name}`}
        value={capability.value}
        disabled={disabled}
        onChange={(event) => send(event.target.value)}
      >
        {capability.options.map((option) => (
          <option value={option} key={option}>{option.replaceAll("_", " ")}</option>
        ))}
      </select>
    );
  }

  const active =
    capability.kind === "brightness"
      ? Number(capability.value) > 0
      : capability.value === true;
  const next = capability.kind === "brightness" ? (active ? 0 : 70) : !active;
  const isLock = capability.kind === "lock";
  return (
    <button
      className={active ? "on" : ""}
      disabled={disabled}
      onClick={() => send(next)}
      aria-label={
        isLock
          ? `${active ? "Unlock" : "Lock"} ${device.name}`
          : `${active ? "Turn off" : "Turn on"} ${device.name}`
      }
    >
      {isLock ? active ? <LockKeyhole /> : <LockKeyholeOpen /> : <Power />}
    </button>
  );
}

import { Blinds, Droplets, Lightbulb, LockKeyhole } from "lucide-react";
import { displayValue } from "../domain";
import type { Device } from "../types";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
export default function DeviceRow({ device }: { device: Device }) {
  const controls = device.capabilities.filter((capability) => capability.writable);
  const control = controls[0];
  const reading = device.capabilities[0];
  const active =
    typeof control?.value === "number" ? control.value > 0 : control?.value === true;
  const status = !device.available
    ? "Unavailable"
    : control
      ? control.kind === "lock"
        ? active ? "Locked" : "Unlocked"
        : typeof control.value === "number"
          ? displayValue(control)
          : active ? "On" : "Off"
      : displayValue(reading);
  const Icon = control?.kind === "lock"
    ? LockKeyhole
    : control?.kind === "cover_position"
      ? Blinds
      : control?.kind === "valve_position"
        ? Droplets
        : Lightbulb;
  return (
    <div className="device">
      <span>
        <Icon />
      </span>
      <div>
        <b>{device.name}</b>
        <small>{status}</small>
      </div>
      {controls.length > 0 && (
        <div className="device-controls">
          {controls.map((capability) => (
            <DeviceCapabilityControl
              key={capability.id}
              device={device}
              capability={capability}
            />
          ))}
        </div>
      )}
    </div>
  );
}

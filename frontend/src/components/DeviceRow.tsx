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
    <div className="flex min-h-12.5 items-center gap-2.5 border-b border-[var(--separator)] px-1 py-2 last:border-b-0">
      <span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--surface-muted)] text-amber-500">
        <Icon className="size-4" />
      </span>
      <div className="flex min-w-0 flex-1 flex-col">
        <b className="truncate text-[11px]">{device.name}</b>
        <small className="text-[9px] text-[var(--text-muted)]">{status}</small>
      </div>
      {controls.length > 0 && (
        <div className="device-controls ml-auto flex min-w-0 items-center gap-1.5">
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

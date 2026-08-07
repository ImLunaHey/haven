import { Lightbulb, Power } from "lucide-react";
import { api } from "../api";
import { displayValue, numericValue } from "../domain";
import type { Device } from "../types";
export default function DeviceRow({ device }: { device: Device }) {
  const control = device.capabilities.find(
    (c) => c.writable && ["switch", "fan", "brightness"].includes(c.kind),
  );
  const reading = device.capabilities[0];
  const on =
    control?.kind === "brightness"
      ? numericValue(control) > 0
      : control?.value === true;
  const toggle = () =>
    control &&
    api.command(
      device.id,
      control.id,
      control.kind === "brightness" ? (on ? 0 : 70) : !on,
    );
  const status = !device.available
    ? "Unavailable"
    : control
      ? on
        ? "On"
        : "Off"
      : displayValue(reading);
  return (
    <div className="device">
      <span>
        <Lightbulb />
      </span>
      <div>
        <b>{device.name}</b>
        <small>{status}</small>
      </div>
      {control && (
        <button
          className={on ? "on" : ""}
          onClick={toggle}
          aria-label={`${on ? "Turn off" : "Turn on"} ${device.name}`}
        >
          <Power />
        </button>
      )}
    </div>
  );
}

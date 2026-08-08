import type { Capability } from "../types";
import { formatControlValue, type NumericControlSpec } from "./capabilityControlSpec";

export default function CapabilityRangeControl({
  capability,
  deviceName,
  disabled,
  spec,
  onChange,
}: {
  capability: Capability;
  deviceName: string;
  disabled: boolean;
  spec: NumericControlSpec;
  onChange: (value: number) => void;
}) {
  const value = Number(capability.value);
  return (
    <label className="position-control">
      <span className="sr-only">{capability.name}</span>
      <input
        aria-label={`${deviceName} ${capability.name}`}
        type="range"
        min={spec.min}
        max={spec.max}
        step={spec.step}
        value={value}
        disabled={disabled}
        onChange={(event) => onChange(Number(event.target.value))}
      />
      <output>{formatControlValue(capability, value)}</output>
    </label>
  );
}

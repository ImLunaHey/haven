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
    <div className="position-control [display:flex] [align-items:center] [gap:8px] [width:min(190px,34vw)] [&_input]:[width:100%] [&_input]:[min-width:70px] [&_input]:[accent-color:var(--accent)] [&_output]:[min-width:32px] [&_output]:[color:var(--text-muted)] [&_output]:[font-size:10px] [&_output]:[font-variant-numeric:tabular-nums] [&_output]:[text-align:right] max-[620px]:[width:100%] max-[620px]:[max-width:none]">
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
    </div>
  );
}

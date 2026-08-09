import { useEffect, useState } from "react";
import type { Capability } from "../types";

export default function CapabilityNumberControl({
  capability,
  deviceName,
  disabled,
  onChange,
}: {
  capability: Capability;
  deviceName: string;
  disabled: boolean;
  onChange: (value: number) => void;
}) {
  const [value, setValue] = useState(String(capability.value));
  useEffect(() => setValue(String(capability.value)), [capability.value]);
  return (
    <form
      className="inline-capability-form"
      onSubmit={(event) => {
        event.preventDefault();
        const parsed = Number(value);
        if (Number.isFinite(parsed)) onChange(parsed);
      }}
    >
      <input
        aria-label={`${deviceName} ${capability.name}`}
        type="number"
        min={capability.constraints?.minimum ?? undefined}
        max={capability.constraints?.maximum ?? undefined}
        step={capability.constraints?.step ?? undefined}
        value={value}
        disabled={disabled}
        onChange={(event) => setValue(event.target.value)}
      />
      {capability.unit && <span>{capability.unit}</span>}
      <button type="submit" disabled={disabled}>Set</button>
    </form>
  );
}

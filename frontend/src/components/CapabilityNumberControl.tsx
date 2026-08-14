import { useState } from "react";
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
  const [draft, setDraft] = useState<string | null>(null);
  const value = draft ?? String(capability.value);
  return (
    <form
      className="inline-capability-form [display:flex] [align-items:center] [gap:5px] [&_input]:[width:84px] [&_input]:[min-width:0] [&_input]:[padding:7px_8px] [&_input]:[border:1px_solid_var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_span]:[color:var(--text-muted)] [&_span]:[font-size:10px] max-[620px]:[width:100%] max-[620px]:[max-width:none] max-[620px]:[&_input]:[flex:1] max-[620px]:[&_input]:[width:auto]"
      onSubmit={(event) => {
        event.preventDefault();
        const parsed = Number(value);
        if (Number.isFinite(parsed)) {
          onChange(parsed);
          setDraft(null);
        }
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
        onChange={(event) => setDraft(event.target.value)}
      />
      {capability.unit && <span>{capability.unit}</span>}
      <button type="submit" disabled={disabled}>Set</button>
    </form>
  );
}

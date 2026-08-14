import { useState } from "react";
import type { Capability } from "../types";

export default function CapabilityTextControl({
  capability,
  deviceName,
  disabled,
  onChange,
}: {
  capability: Capability;
  deviceName: string;
  disabled: boolean;
  onChange: (value: string) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const value = draft ?? String(capability.value);
  return (
    <form
      className="inline-capability-form [display:flex] [align-items:center] [gap:5px] [&_input]:[width:84px] [&_input]:[min-width:0] [&_input]:[padding:7px_8px] [&_input]:[border:1px_solid_var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_span]:[color:var(--text-muted)] [&_span]:[font-size:10px] max-[620px]:[width:100%] max-[620px]:[max-width:none] max-[620px]:[&_input]:[flex:1] max-[620px]:[&_input]:[width:auto]"
      onSubmit={(event) => {
        event.preventDefault();
        onChange(value.trim());
        setDraft(null);
      }}
    >
      <input
        aria-label={`${deviceName} ${capability.name}`}
        value={value}
        type={capability.constraints?.password ? "password" : capability.constraints?.has_date && capability.constraints?.has_time ? "datetime-local" : capability.constraints?.has_date ? "date" : capability.constraints?.has_time ? "time" : "text"}
        minLength={capability.constraints?.minimum_length ?? undefined}
        maxLength={capability.constraints?.maximum_length ?? undefined}
        pattern={capability.constraints?.pattern ?? undefined}
        disabled={disabled}
        onChange={(event) => setDraft(event.target.value)}
      />
      <button type="submit" disabled={disabled}>Send</button>
    </form>
  );
}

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
      className="inline-capability-form"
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

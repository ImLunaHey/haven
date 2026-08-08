import { useEffect, useState } from "react";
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
  const [value, setValue] = useState(String(capability.value));
  useEffect(() => setValue(String(capability.value)), [capability.value]);
  return (
    <form
      className="inline-capability-form"
      onSubmit={(event) => {
        event.preventDefault();
        onChange(value.trim());
      }}
    >
      <input
        aria-label={`${deviceName} ${capability.name}`}
        value={value}
        disabled={disabled}
        onChange={(event) => setValue(event.target.value)}
      />
      <button type="submit" disabled={disabled}>Send</button>
    </form>
  );
}

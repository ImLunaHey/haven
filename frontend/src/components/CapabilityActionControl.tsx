import { Play } from "lucide-react";
import type { Capability } from "../types";

export default function CapabilityActionControl({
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
  return (
    <button
      type="button"
      disabled={disabled}
      aria-label={`Run ${deviceName} ${capability.name}`}
      onClick={() => onChange("press")}
    >
      <Play />
    </button>
  );
}

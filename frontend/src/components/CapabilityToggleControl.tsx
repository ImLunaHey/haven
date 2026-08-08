import { LockKeyhole, LockKeyholeOpen, Power } from "lucide-react";
import type { Capability } from "../types";

export default function CapabilityToggleControl({
  capability,
  deviceName,
  disabled,
  onChange,
}: {
  capability: Capability;
  deviceName: string;
  disabled: boolean;
  onChange: (value: boolean) => void;
}) {
  const active = capability.value === true;
  const isLock = capability.kind === "lock";
  return (
    <button
      className={active ? "on" : ""}
      disabled={disabled}
      onClick={() => onChange(!active)}
      aria-label={
        isLock
          ? `${active ? "Unlock" : "Lock"} ${deviceName}`
          : `${active ? "Turn off" : "Turn on"} ${deviceName} ${capability.name}`
      }
    >
      {isLock ? active ? <LockKeyhole /> : <LockKeyholeOpen /> : <Power />}
    </button>
  );
}

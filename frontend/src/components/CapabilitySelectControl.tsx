import type { Capability } from "../types";

export default function CapabilitySelectControl({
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
    <select
      className="device-select [max-width:180px] [min-width:0] [border:1px_solid_var(--border)] [border-radius:var(--control-radius)] [background:var(--surface-muted)] [color:var(--text)] [padding:7px_9px] [text-transform:capitalize] max-[620px]:[width:100%] max-[620px]:[max-width:none] [border-color:var(--separator)]"
      aria-label={`${deviceName} ${capability.name}`}
      value={String(capability.value)}
      disabled={disabled}
      onChange={(event) => onChange(event.target.value)}
    >
      {capability.options.map((option) => (
        <option value={option} key={option}>{option.replaceAll("_", " ")}</option>
      ))}
    </select>
  );
}

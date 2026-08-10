import type { Value } from "../types";
import type { AutomationSensor } from "./automationEditorModel";

interface ActionCapabilityValueFieldProps {
  actionIndex: number;
  control: AutomationSensor;
  value: Value;
  onChange: (value: Value) => void;
}

export default function ActionCapabilityValueField({
  actionIndex,
  control,
  value,
  onChange,
}: ActionCapabilityValueFieldProps) {
  const capability = control.capability;
  const label = `Action ${actionIndex + 1} value`;

  if (typeof capability.value === "boolean") {
    return (
      <select
        aria-label={label}
        value={value === false ? "off" : "on"}
        onChange={(event) => onChange(event.target.value === "on")}
      >
        <option value="on">On</option>
        <option value="off">Off</option>
      </select>
    );
  }

  if (typeof capability.value === "number") {
    return (
      <input
        aria-label={label}
        type="number"
        value={typeof value === "number" ? value : capability.value}
        onChange={(event) => onChange(Number(event.target.value))}
      />
    );
  }

  if (Array.isArray(capability.value)) {
    return (
      <select
        multiple
        aria-label={label}
        value={Array.isArray(value) ? value : []}
        onChange={(event) =>
          onChange(Array.from(event.target.selectedOptions, (option) => option.value))
        }
      >
        {capability.options.map((option) => (
          <option key={option} value={option}>
            {option.replaceAll("_", " ")}
          </option>
        ))}
      </select>
    );
  }

  if (capability.options.length) {
    return (
      <select
        aria-label={label}
        value={typeof value === "string" ? value : capability.options[0]}
        onChange={(event) => onChange(event.target.value)}
      >
        {capability.options.map((option) => (
          <option key={option} value={option}>
            {option.replaceAll("_", " ")}
          </option>
        ))}
      </select>
    );
  }

  return (
    <input
      aria-label={label}
      type="text"
      value={typeof value === "string" ? value : ""}
      onChange={(event) => onChange(event.target.value)}
    />
  );
}

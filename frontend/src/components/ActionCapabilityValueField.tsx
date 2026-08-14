import type { Value } from "../types";
import { readNumberInput } from "../utils/inputNumbers";
import { isButtonConfiguration, isLightColors, isLightMatrix, isLightingEffect, isStringList } from "../capabilityValues";
import type { AutomationSensor } from "./automationEditorModel";
import LightZoneValueEditor from "./LightZoneValueEditor";
import LightMatrixValueEditor from "./LightMatrixValueEditor";
import LightingEffectValueEditor from "./LightingEffectValueEditor";
import ButtonConfigurationValueEditor from "./ButtonConfigurationValueEditor";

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
        onChange={(event) =>
          onChange(readNumberInput(event.currentTarget, capability.value as number))
        }
      />
    );
  }

  if (isLightColors(capability.value)) {
    return <LightZoneValueEditor colors={isLightColors(value) ? value : capability.value} onChange={onChange} />;
  }

  if (isLightMatrix(capability.value)) {
    return <LightMatrixValueEditor matrix={isLightMatrix(value) ? value : capability.value} onChange={onChange} />;
  }

  if (isLightingEffect(capability.value)) {
    return <LightingEffectValueEditor effect={isLightingEffect(value) ? value : capability.value} options={capability.options} onChange={onChange} />;
  }

  if (isButtonConfiguration(capability.value)) {
    return <ButtonConfigurationValueEditor configuration={isButtonConfiguration(value) ? value : capability.value} onChange={onChange} />;
  }

  if (isStringList(capability.value)) {
    return (
      <select
        multiple
        aria-label={label}
        value={isStringList(value) ? value : []}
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

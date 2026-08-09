import type { HelperOptions, VirtualDeviceTemplate } from "./types";

export type HelperDraft = {
  initialBoolean: boolean;
  initialNumber: string;
  initialText: string;
  minimum: string;
  maximum: string;
  step: string;
  unit: string;
  options: string;
  minimumLength: string;
  maximumLength: string;
  pattern: string;
  password: boolean;
  hasDate: boolean;
  hasTime: boolean;
  sourceCapabilityIds: string[];
  mode: string;
  lower: string;
  upper: string;
  window: string;
};

export const helperTemplates = new Set<VirtualDeviceTemplate>([
  "input_boolean",
  "input_number",
  "input_datetime",
  "input_select",
  "input_text",
  "input_button",
  "counter",
  "threshold",
  "min_max",
  "derivative",
  "integral",
  "statistics",
  "filter",
  "trend",
]);

export function defaultHelperDraft(): HelperDraft {
  return {
    initialBoolean: false,
    initialNumber: "0",
    initialText: "",
    minimum: "0",
    maximum: "100",
    step: "1",
    unit: "",
    options: "Home, Away",
    minimumLength: "0",
    maximumLength: "100",
    pattern: "",
    password: false,
    hasDate: true,
    hasTime: true,
    sourceCapabilityIds: [],
    mode: "mean",
    lower: "",
    upper: "",
    window: "20",
  };
}

export function helperOptionsFromDraft(
  template: VirtualDeviceTemplate,
  draft: HelperDraft,
): HelperOptions | undefined {
  switch (template) {
    case "input_boolean":
      return { initial_boolean: draft.initialBoolean };
    case "input_number":
    case "counter":
      return {
        initial_number: Number(draft.initialNumber),
        minimum: Number(draft.minimum),
        maximum: Number(draft.maximum),
        step: Number(draft.step),
        ...(draft.unit.trim() ? { unit: draft.unit.trim() } : {}),
      };
    case "input_datetime":
      return {
        has_date: draft.hasDate,
        has_time: draft.hasTime,
        ...(draft.initialText ? { initial_text: draft.initialText } : {}),
      };
    case "input_select":
      return {
        options: draft.options.split(",").map((option) => option.trim()).filter(Boolean),
        ...(draft.initialText.trim() ? { initial_text: draft.initialText.trim() } : {}),
      };
    case "input_text":
      return {
        initial_text: draft.initialText,
        minimum_length: Number(draft.minimumLength),
        maximum_length: Number(draft.maximumLength),
        ...(draft.pattern.trim() ? { pattern: draft.pattern.trim() } : {}),
        password: draft.password,
      };
    case "input_button":
      return {};
    case "threshold":
    case "min_max":
    case "derivative":
    case "integral":
    case "statistics":
    case "filter":
    case "trend":
      {
      const mode = template === "integral" ? "hours"
        : template === "min_max" || template === "statistics" ? draft.mode : undefined;
      return {
        source_capability_ids: draft.sourceCapabilityIds,
        window: Number(draft.window),
        ...(mode ? { mode } : {}),
        ...(draft.lower ? { lower: Number(draft.lower) } : {}),
        ...(draft.upper ? { upper: Number(draft.upper) } : {}),
        ...(draft.unit.trim() ? { unit: draft.unit.trim() } : {}),
      };
      }
    default:
      return undefined;
  }
}

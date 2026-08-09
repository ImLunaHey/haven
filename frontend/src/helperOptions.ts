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
  coefficients: string;
  timezone: string;
  actuatorCapabilityId: string;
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
  "group",
  "mold_indicator",
  "compensation",
  "bayesian",
  "proximity",
  "utility_meter",
  "history_stats",
  "template",
  "times_of_day",
  "workday",
  "holiday",
  "random",
  "generic_thermostat",
  "generic_hygrostat",
  "timer",
  "alert",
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
    coefficients: "",
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC",
    actuatorCapabilityId: "",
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
    case "times_of_day":
    case "workday":
    case "holiday":
      return {
        options: draft.options.split(",").map((value) => value.trim()).filter(Boolean),
        timezone: draft.timezone,
      };
    case "random":
      return {
        lower: Number(draft.lower || 0),
        upper: Number(draft.upper || 100),
        ...(draft.unit.trim() ? { unit: draft.unit.trim() } : {}),
      };
    case "generic_thermostat":
    case "generic_hygrostat":
      return {
        source_capability_ids: draft.sourceCapabilityIds.slice(0, 1),
        actuator_capability_id: draft.actuatorCapabilityId,
        initial_number: Number(draft.initialNumber) || (template === "generic_hygrostat" ? 55 : 21),
        lower: Number(draft.lower || (template === "generic_hygrostat" ? 2 : 0.3)),
        upper: Number(draft.upper || (template === "generic_hygrostat" ? 2 : 0.3)),
        step: Number(draft.step || 0.5),
        ...(draft.minimum ? { minimum: Number(draft.minimum) } : {}),
        ...(draft.maximum ? { maximum: Number(draft.maximum) } : {}),
      };
    case "timer":
      return { initial_number: Number(draft.initialNumber) || 300 };
    case "alert":
      return { source_capability_ids: draft.sourceCapabilityIds.slice(0, 1) };
    case "threshold":
    case "min_max":
    case "derivative":
    case "integral":
    case "statistics":
    case "filter":
    case "trend":
    case "group":
    case "mold_indicator":
    case "compensation":
    case "bayesian":
    case "proximity":
    case "utility_meter":
    case "history_stats":
    case "template":
      {
      const mode = template === "integral" ? "hours"
        : template === "group" ? (["any", "all"].includes(draft.mode) ? draft.mode : "any")
          : template === "history_stats" ? (["ratio", "time", "count"].includes(draft.mode) ? draft.mode : "ratio")
            : ["min_max", "statistics", "template"].includes(template) ? draft.mode : undefined;
      return {
        source_capability_ids: draft.sourceCapabilityIds,
        window: Number(draft.window),
        ...(mode ? { mode } : {}),
        ...(draft.lower ? { lower: Number(draft.lower) } : {}),
        ...(draft.upper ? { upper: Number(draft.upper) } : {}),
        ...(draft.unit.trim() ? { unit: draft.unit.trim() } : {}),
        ...(draft.coefficients.trim() ? { coefficients: draft.coefficients.split(",").map((value) => Number(value.trim())) } : {}),
      };
      }
    default:
      return undefined;
  }
}

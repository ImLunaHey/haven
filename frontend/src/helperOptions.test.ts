import { describe, expect, it } from "vitest";
import { defaultHelperDraft, helperOptionsFromDraft } from "./helperOptions";

describe("helper option conversion", () => {
  it("builds constrained number options", () => {
    const draft = { ...defaultHelperDraft(), minimum: "-5", maximum: "25", step: "0.5", initialNumber: "12.5", unit: "°C" };
    expect(helperOptionsFromDraft("input_number", draft)).toEqual({ initial_number: 12.5, minimum: -5, maximum: 25, step: 0.5, unit: "°C" });
  });

  it("normalizes select choices", () => {
    const draft = { ...defaultHelperDraft(), options: "Home, Away, Night", initialText: "Night" };
    expect(helperOptionsFromDraft("input_select", draft)).toEqual({ options: ["Home", "Away", "Night"], initial_text: "Night" });
  });

  it("does not attach helper data to hardware fixtures", () => {
    expect(helperOptionsFromDraft("light", defaultHelperDraft())).toBeUndefined();
  });

  it("builds structured calculated helper definitions", () => {
    const draft = { ...defaultHelperDraft(), sourceCapabilityIds: ["source-a", "source-b"], mode: "range", window: "12", unit: "°C" };
    expect(helperOptionsFromDraft("min_max", draft)).toEqual({
      source_capability_ids: ["source-a", "source-b"],
      mode: "range",
      window: 12,
      unit: "°C",
    });
  });
});

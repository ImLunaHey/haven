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

  it("builds controller, timer and local-calendar helpers", () => {
    const controller = { ...defaultHelperDraft(), sourceCapabilityIds: ["temperature"], actuatorCapabilityId: "heater", initialNumber: "21", lower: "0.3", upper: "0.4" };
    expect(helperOptionsFromDraft("generic_thermostat", controller)).toEqual(expect.objectContaining({
      source_capability_ids: ["temperature"],
      actuator_capability_id: "heater",
      initial_number: 21,
      lower: 0.3,
      upper: 0.4,
    }));
    expect(helperOptionsFromDraft("timer", { ...defaultHelperDraft(), initialNumber: "90" })).toEqual({ initial_number: 90 });
    expect(helperOptionsFromDraft("times_of_day", { ...defaultHelperDraft(), options: "06:00, 22:30", timezone: "Europe/London" })).toEqual({ options: ["06:00", "22:30"], timezone: "Europe/London" });
  });
});

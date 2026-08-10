import { describe, expect, it } from "vitest";
import { initialControlValue } from "./automationEditorModel";

describe("initialControlValue", () => {
  it("keeps scalar and populated list values", () => {
    expect(initialControlValue({ value: false, options: [] })).toBe(false);
    expect(initialControlValue({ value: ["office"], options: ["office"] })).toEqual(["office"]);
  });

  it("uses capability options for unset selections", () => {
    expect(initialControlValue({ value: [], options: ["office", "lounge"] })).toEqual(["office"]);
    expect(initialControlValue({ value: "", options: ["quiet", "boost"] })).toBe("quiet");
  });

  it("returns a safe default without a capability", () => {
    expect(initialControlValue()).toBe(true);
  });
});

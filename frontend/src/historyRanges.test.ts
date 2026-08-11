import { describe, expect, it } from "vitest";
import { HISTORY_RANGES, isLifetimeHistoryRange } from "./historyRanges";

describe("history ranges", () => {
  it("keeps lifetime as an explicit API range", () => {
    expect(HISTORY_RANGES.at(-1)).toEqual({
      value: "lifetime",
      shortLabel: "ALL",
      label: "Lifetime",
    });
    expect(isLifetimeHistoryRange("lifetime")).toBe(true);
    expect(isLifetimeHistoryRange("12m")).toBe(false);
  });
});

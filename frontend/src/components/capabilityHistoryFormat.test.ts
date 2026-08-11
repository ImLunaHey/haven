import { describe, expect, it } from "vitest";
import {
  capabilityHistoryRangeDescription,
  capabilityHistoryRangeLabel,
  formatCapabilityHistoryAxisTime,
} from "./capabilityHistoryFormat";

describe("capability history formatting", () => {
  it("describes lifetime history without implying a fixed cutoff", () => {
    expect(capabilityHistoryRangeLabel("lifetime")).toBe("Lifetime");
    expect(capabilityHistoryRangeDescription("lifetime")).toBe("all recorded history");
  });

  it("includes a year on lifetime chart ticks", () => {
    const label = formatCapabilityHistoryAxisTime("2024-02-01T12:00:00Z", "lifetime");
    expect(label).toContain("24");
  });
});

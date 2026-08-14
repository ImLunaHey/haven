import { describe, expect, it } from "vitest";
import { formatCapabilityNumber } from "./capabilityValueFormat";

describe("formatCapabilityNumber", () => {
  it("scales elapsed time into compact readable units", () => {
    expect(formatCapabilityNumber(250, "ms")).toBe("250ms");
    expect(formatCapabilityNumber(1_500, "ms")).toBe("1.5s");
    expect(formatCapabilityNumber(90, "s")).toBe("1m 30s");
    expect(formatCapabilityNumber(4_200, "s")).toBe("1hr 10m");
    expect(formatCapabilityNumber(214_881, "s")).toBe("2d 11hr");
  });

  it("preserves measurement formatting for non-duration units", () => {
    expect(formatCapabilityNumber(466, "ppm")).toBe("466.0ppm");
  });
});

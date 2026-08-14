import { describe, expect, it } from "vitest";
import { timeSeriesExtent } from "./timeSeriesExtent";

describe("timeSeriesExtent", () => {
  it("keeps a temperature range independent from zero", () => {
    expect(timeSeriesExtent([{
      data: [
        { value: 25.58 },
        { value: 29.79 },
        { value: 36.21 },
      ],
    }])).toEqual([25.58, 36.21]);
  });

  it("includes interval boundaries and ignores missing values", () => {
    expect(timeSeriesExtent([
      { data: [{ value: null }, { value: 4 }] },
      { data: [{ value: null, lower: 2, upper: 7 }] },
    ])).toEqual([2, 7]);
  });

  it("returns no extent without finite chart values", () => {
    expect(timeSeriesExtent([{ data: [{ value: null }] }])).toBeUndefined();
  });
});

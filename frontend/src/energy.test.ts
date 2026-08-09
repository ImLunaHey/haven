import { describe, expect, it } from "vitest";
import { formatEnergy, formatPower } from "./energy";

describe("energy formatting", () => {
  it("uses watts for small loads and kilowatts for large loads", () => {
    expect(formatPower(72)).toBe("72 W");
    expect(formatPower(1420)).toBe("1.42 kW");
  });

  it("formats daily energy consistently", () => {
    expect(formatEnergy(4.823)).toBe("4.82 kWh");
  });
});

import { describe, expect, it } from "vitest";
import { formatDataRate, formatNetworkKind, formatPortSpeed, formatUptime } from "./network";

describe("network formatting", () => {
  it("formats live rates without overstating missing telemetry", () => {
    expect(formatDataRate(0)).toBe("0 bps");
    expect(formatDataRate(8_400)).toBe("8.4 Kbps");
    expect(formatDataRate(12_400_000)).toBe("12 Mbps");
  });

  it("formats uptime and infrastructure kinds", () => {
    expect(formatUptime(90_000)).toBe("1d 1h");
    expect(formatUptime(undefined)).toBe("Just connected");
    expect(formatNetworkKind("access_point")).toBe("Access Point");
  });

  it("formats negotiated port speeds", () => {
    expect(formatPortSpeed(10_000)).toBe("10G");
    expect(formatPortSpeed(2_500)).toBe("2.5G");
    expect(formatPortSpeed(100)).toBe("100M");
    expect(formatPortSpeed(null)).toBe("—");
  });
});

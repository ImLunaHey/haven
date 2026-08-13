import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import IBeaconDetails from "./IBeaconDetails";

describe("IBeaconDetails", () => {
  it("presents live proximity, signal, and stable beacon identity", () => {
    render(<IBeaconDetails device={{
      address: "ibeacon:f7826da6-4fa2-4e98-8024-bc5b71e0893e:1:42",
      name: "Keys",
      protocol: "ibeacon",
      last_seen: "2026-08-11T00:00:00Z",
      rssi: -65,
      scope: "room",
      observations: [
        { kind: "presence", value: true },
        { kind: "distance", value: 1.6, unit: "m" },
        { kind: "signal_strength", value: -65, unit: "dBm" },
      ],
    }} />);

    expect(screen.getByRole("region", { name: "iBeacon proximity" })).toBeInTheDocument();
    expect(screen.getByText("Near")).toBeInTheDocument();
    expect(screen.getByText("1.6 m")).toBeInTheDocument();
    expect(screen.getByText("-65 dBm")).toBeInTheDocument();
    expect(screen.getByText(/Beacon 1:42/)).toBeInTheDocument();
  });
});

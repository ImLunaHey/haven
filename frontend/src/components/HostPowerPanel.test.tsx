import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Capability, Device } from "../types";
import HostPowerPanel from "./HostPowerPanel";

function flag(id: string, name: string, value: boolean): Capability {
  return { id, name, kind: "problem", writable: false, unit: null, value, state_class: null, options: [], constraints: null };
}

const device: Device = {
  id: "pi-power",
  room_id: "office",
  name: "Raspberry Pi power",
  available: true,
  metadata: { protocol: "rpi_power", integration: "rpi_power", address: "rpi-power:host", manufacturer: "Raspberry Pi", model: "Power supply monitor", last_seen: "2026-08-11T00:00:00Z", energy_role: null, helper: null },
  capabilities: [
    flag("problem", "Under-voltage detected", true),
    flag("now", "Under-voltage now", false),
    flag("throttled", "CPU throttled", false),
    flag("throttled-before", "CPU throttled before", true),
    flag("capped", "Frequency capped", false),
    flag("capped-before", "Frequency capped before", false),
    flag("thermal", "Thermal soft limit", false),
    flag("thermal-before", "Thermal soft limit before", false),
  ],
};

it("distinguishes current host health from sticky firmware history", () => {
  render(<HostPowerPanel device={device} />);
  const panel = screen.getByRole("region", { name: "Raspberry Pi power health" });
  expect(panel).toHaveTextContent("Power issue detected");
  expect(panel).toHaveTextContent("VoltageStable");
  expect(panel).toHaveTextContent("CPU throttled · seen");
});

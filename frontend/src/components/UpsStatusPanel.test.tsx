import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import type { Capability, Device } from "../types";
import { wrap } from "../test/componentTestHarness";
import UpsStatusPanel from "./UpsStatusPanel";

afterEach(() => vi.restoreAllMocks());

function capability(id: string, kind: Capability["kind"], value: Capability["value"], unit: string | null = null): Capability {
  return { id, kind, name: kind, value, unit, writable: kind === "ups_command", state_class: null, options: kind === "ups_command" ? ["beeper.toggle", "test.battery.start.quick", "shutdown.stayoff"] : [], constraints: null };
}

const ups: Device = {
  id: "rack-ups",
  room_id: "office",
  name: "Rack UPS",
  available: true,
  metadata: { protocol: "nut", integration: "nut", address: "nut:rack", manufacturer: "APC", model: "Smart-UPS", last_seen: "2026-08-11T00:00:00Z", energy_role: null, helper: null },
  capabilities: [
    capability("status", "enumeration", "online, charging"),
    capability("battery", "battery", 87, "%"),
    capability("runtime", "duration", 4_200, "s"),
    capability("load", "load_percentage", 31, "%"),
    capability("power", "power", 340, "W"),
    { ...capability("voltage", "voltage", 231.2, "V"), name: "Input Voltage" },
    capability("line", "power_detected", true),
    capability("problem", "problem", false),
    capability("commands", "ups_command", "ready"),
  ],
};

it("renders UPS telemetry and executes advertised safe operations", async () => {
  const send = vi.fn();
  wrap(<UpsStatusPanel device={ups} onOperation={send} />);
  expect(screen.getByRole("region", { name: "UPS operations" })).toHaveTextContent("87%");
  expect(screen.getByText("1h 10m")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Toggle beeper" }));
  expect(send).toHaveBeenCalledWith("beeper.toggle");
});

it("guards commands that can interrupt connected equipment", async () => {
  const send = vi.fn();
  vi.spyOn(window, "confirm").mockReturnValue(false);
  wrap(<UpsStatusPanel device={ups} onOperation={send} />);
  await userEvent.click(screen.getByRole("button", { name: "Shutdown and stay off" }));
  expect(send).not.toHaveBeenCalled();
});

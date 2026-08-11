import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Capability, Device } from "../types";
import { wrap } from "../test/componentTestHarness";
import SanitisingCyclePanel from "./SanitisingCyclePanel";

function capability(id: string, kind: Capability["kind"], name: string, value: Capability["value"], writable = false): Capability {
  return { id, kind, name, value, writable, unit: kind.includes("duration") || kind === "duration" ? "s" : null, state_class: null, options: [], constraints: null };
}

const cleanLight: Device = {
  id: "clean-light",
  room_id: "lounge",
  name: "Clean light",
  available: true,
  metadata: { protocol: "lifx", integration: "lifx", address: "lifx:clean:light", manufacturer: "LIFX", model: "Clean", last_seen: "2026-08-11T07:00:00Z", energy_role: null, helper: null },
  capabilities: [
    capability("cycle", "sanitising_cycle", "Sanitising cycle", false, true),
    capability("remaining", "duration", "Sanitising cycle remaining", 0),
    capability("length", "sanitising_duration", "Sanitising duration", 3_600, true),
    capability("indicator", "sanitising_indicator", "Completion indication", true, true),
    capability("result", "enumeration", "Last sanitising result", "completed"),
  ],
};

it("starts a cycle and changes its default duration through typed capabilities", async () => {
  const send = vi.fn();
  wrap(<SanitisingCyclePanel device={cleanLight} onCommand={send} />);
  expect(screen.getByRole("region", { name: "Sanitising cycle" })).toHaveTextContent("Sanitising ready");
  expect(screen.getByText("completed")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Start cycle" }));
  expect(send).toHaveBeenCalledWith(expect.objectContaining({ id: "cycle" }), true);
  await userEvent.click(screen.getByRole("button", { name: "2h" }));
  expect(send).toHaveBeenCalledWith(expect.objectContaining({ id: "length" }), 7_200);
});

it("shows remaining time and stops an active cycle", async () => {
  const send = vi.fn();
  const running = { ...cleanLight, capabilities: cleanLight.capabilities.map((item) => item.id === "cycle" ? { ...item, value: true } : item.id === "remaining" ? { ...item, value: 1_800 } : item) };
  wrap(<SanitisingCyclePanel device={running} onCommand={send} />);
  expect(screen.getByText("30 min")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Stop cycle" }));
  expect(send).toHaveBeenCalledWith(expect.objectContaining({ id: "cycle" }), false);
});

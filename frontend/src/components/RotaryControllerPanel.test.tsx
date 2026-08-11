import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Capability, Device } from "../types";
import { wrap } from "../test/componentTestHarness";
import RotaryControllerPanel from "./RotaryControllerPanel";

const capability = (id: string, name: string, kind: Capability["kind"], value: string): Capability => ({
  id,
  name,
  kind,
  value,
  writable: false,
  unit: null,
  state_class: null,
  options: [],
  constraints: null,
});

const device: Device = {
  id: "wheel",
  room_id: "office",
  name: "Office Scroll Wheel",
  available: true,
  metadata: { protocol: "matter", integration: "matter", address: "matter:7", manufacturer: "IKEA", model: "BILRESA", last_seen: null, energy_role: null, helper: null },
  capabilities: [
    capability("dial-1", "Channel 1 dial", "dimmer_event", "clockwise_12"),
    capability("button-1", "Channel 1 button", "button_event", "double_press"),
    capability("dial-2", "Channel 2 dial", "dimmer_event", "counterclockwise_1"),
    capability("button-2", "Channel 2 button", "button_event", "idle"),
    capability("dial-3", "Channel 3 dial", "dimmer_event", "idle"),
    capability("button-3", "Channel 3 button", "button_event", "triple_press"),
  ],
};

it("renders each rotary channel with useful live gesture detail", () => {
  wrap(<RotaryControllerPanel device={device} />);

  expect(screen.getByRole("region", { name: "Rotary controller" })).toBeInTheDocument();
  expect(screen.getAllByText(/Channel [123]/)).toHaveLength(3);
  expect(screen.getByText("12 ticks right")).toBeInTheDocument();
  expect(screen.getByText("1 tick left")).toBeInTheDocument();
  expect(screen.getByText("double press")).toBeInTheDocument();
  expect(screen.getAllByText("Waiting for input")).toHaveLength(2);
  expect(screen.getAllByText("Press wheel")).toHaveLength(3);
  expect(screen.getAllByText("Wheel press")).toHaveLength(3);
  expect(screen.getByText(/lower button only selects the active channel/i)).toBeInTheDocument();
});

it("stays hidden for devices without rotary capabilities", () => {
  const { container } = wrap(<RotaryControllerPanel device={{ ...device, capabilities: [] }} />);

  expect(container).toBeEmptyDOMElement();
});

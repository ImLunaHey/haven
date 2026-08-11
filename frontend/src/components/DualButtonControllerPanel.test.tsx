import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Capability, Device } from "../types";
import { wrap } from "../test/componentTestHarness";
import DualButtonControllerPanel from "./DualButtonControllerPanel";

const capability = (id: string, name: string, value: string): Capability => ({
  id,
  name,
  kind: "button_event",
  value,
  writable: false,
  unit: null,
  state_class: null,
  options: ["press", "double_press", "long_press", "long_release"],
  constraints: null,
});

const device: Device = {
  id: "dual-buttons",
  room_id: "office",
  name: "Office Dual Buttons",
  available: true,
  metadata: { protocol: "matter", integration: "matter", address: "matter:4", manufacturer: "IKEA of Sweden", model: "BILRESA dual button", last_seen: null, energy_role: null, helper: null },
  capabilities: [
    capability("button-1", "Button 1", "double_press"),
    capability("button-2", "Button 2", "idle"),
  ],
};

it("shows both physical buttons and their live gestures", () => {
  wrap(<DualButtonControllerPanel device={device} />);

  expect(screen.getByRole("region", { name: "Dual-button controller" })).toBeInTheDocument();
  expect(screen.getByText("Button 1")).toBeInTheDocument();
  expect(screen.getByText("Button 2")).toBeInTheDocument();
  expect(screen.getByText("double press")).toBeInTheDocument();
  expect(screen.getByText("Waiting for input")).toBeInTheDocument();
  expect(screen.getByLabelText("Button 1 supported gestures")).toHaveTextContent("SingleDoubleHoldRelease");
});

it("stays hidden for other Matter button devices", () => {
  const { container } = wrap(<DualButtonControllerPanel device={{ ...device, metadata: { ...device.metadata, model: "Other remote" } }} />);

  expect(container).toBeEmptyDOMElement();
});

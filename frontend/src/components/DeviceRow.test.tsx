import { screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import type { Capability, Device, LightMatrix } from "../types";
import { wrap } from "../test/componentTestHarness";
import DeviceRow from "./DeviceRow";

const color = { hue: 20, saturation: 80, brightness: 60, kelvin: 3_500 };
const matrix: LightMatrix = {
  tiles: [
    { index: 0, width: 1, height: 1, x: 0, y: 0, colors: [color] },
    { index: 1, width: 1, height: 1, x: 1, y: 0, colors: [color] },
  ],
};
const capability: Capability = {
  id: "matrix",
  kind: "light_matrix",
  name: "Light matrix",
  writable: true,
  unit: null,
  value: matrix,
  state_class: null,
  options: [],
  constraints: null,
};
const device: Device = {
  id: "tile",
  room_id: "lounge",
  name: "Light panels",
  available: true,
  metadata: {
    protocol: "lifx",
    integration: "lifx",
    address: "lifx:tile:light",
    manufacturer: "LIFX",
    model: "Tile",
    last_seen: null,
    energy_role: null,
    helper: null,
  },
  capabilities: [capability],
};

it("summarises structured lighting without coercing it into a text command", () => {
  const onOpen = vi.fn();
  wrap(<DeviceRow device={device} onOpen={onOpen} />);

  expect(screen.getByText("2 panels")).toBeInTheDocument();
  expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Send" })).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Open Light panels details" })).toBeInTheDocument();
});

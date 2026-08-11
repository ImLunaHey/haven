import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Capability, Device, LightMatrix } from "../types";
import { wrap } from "../test/componentTestHarness";
import DeviceCapabilityControl from "./DeviceCapabilityControl";

const color = { hue: 20, saturation: 80, brightness: 60, kelvin: 3_500 };
const matrix: LightMatrix = {
  tiles: [{
    index: 0,
    width: 1,
    height: 1,
    x: 0,
    y: 0,
    colors: [color],
  }],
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

it("leaves structured values to their dedicated rich editor", () => {
  const { container } = wrap(
    <DeviceCapabilityControl device={device} capability={capability} />,
  );

  expect(container).toBeEmptyDOMElement();
  expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Send" })).not.toBeInTheDocument();
});

import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Capability, Device, LightMatrix } from "../types";
import { wrap } from "../test/componentTestHarness";
import LightMatrixPanel from "./LightMatrixPanel";

const color = { hue: 20, saturation: 80, brightness: 60, kelvin: 3_500 };
const matrix: LightMatrix = { tiles: [{ index: 0, width: 2, height: 2, x: 0, y: 0, colors: [color, color, color, color] }] };
const capability: Capability = { id: "matrix", kind: "light_matrix", name: "Light matrix", writable: true, unit: null, value: matrix, state_class: null, options: [], constraints: null };
const device: Device = { id: "tile", room_id: "lounge", name: "Light panels", available: true, metadata: { protocol: "lifx", integration: "lifx", address: "lifx:tile:light", manufacturer: "LIFX", model: "Tile", last_seen: null, energy_role: null, helper: null }, capabilities: [capability] };

it("shows matrix geometry and sends backend-owned pixel changes", async () => {
  const send = vi.fn();
  wrap(<LightMatrixPanel device={device} onMatrix={send} />);
  expect(screen.getByRole("region", { name: "Matrix lighting" })).toHaveTextContent("4 individually controlled pixels");
  await userEvent.click(screen.getByRole("button", { name: "Warm glow" }));
  expect(send).toHaveBeenCalledWith(capability, expect.objectContaining({ tiles: expect.any(Array) }));
});

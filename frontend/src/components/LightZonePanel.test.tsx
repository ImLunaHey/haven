import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Capability, Device } from "../types";
import { wrap } from "../test/componentTestHarness";
import LightZonePanel from "./LightZonePanel";

const zones: Capability = { id: "zones", kind: "light_zones", name: "Light zones", writable: true, unit: null, value: [{ hue: 0, saturation: 100, brightness: 80, kelvin: 3_500 }, { hue: 120, saturation: 100, brightness: 80, kelvin: 3_500 }], state_class: null, options: [], constraints: null };
const device: Device = { id: "strip", room_id: "lounge", name: "Lightstrip", available: true, capabilities: [zones], metadata: { protocol: "lifx", integration: "lifx", address: "lifx:strip:light", manufacturer: "LIFX", model: "LIFX Z", last_seen: null, energy_role: null, helper: null } };

it("renders every zone and sends typed preset colours", async () => {
  const send = vi.fn();
  wrap(<LightZonePanel device={device} onColors={send} />);
  expect(screen.getByRole("region", { name: "Zoned lighting" })).toHaveTextContent("2 individually addressable zones");
  expect(screen.getAllByLabelText(/Zone \d/)).toHaveLength(2);
  await userEvent.click(screen.getByRole("button", { name: "Spectrum" }));
  expect(send).toHaveBeenCalledWith(zones, expect.arrayContaining([expect.objectContaining({ saturation: 90 })]));
});

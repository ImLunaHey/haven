import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { ButtonConfiguration, Capability, Device } from "../types";
import { wrap } from "../test/componentTestHarness";
import ButtonConfigurationPanel from "./ButtonConfigurationPanel";

const configuration: ButtonConfiguration = {
  haptic_duration_ms: 80,
  backlight_on_color: { hue: 220, saturation: 70, brightness: 60, kelvin: 3500 },
  backlight_off_color: { hue: 220, saturation: 35, brightness: 8, kelvin: 3500 },
};
const capability: Capability = { id: "feedback", kind: "button_configuration", name: "Button feedback", writable: true, unit: null, value: configuration, state_class: null, options: [], constraints: null };
const device: Device = { id: "switch", room_id: "lounge", name: "Wall switch", available: true, metadata: { protocol: "lifx", integration: "lifx", address: "lifx:switch:light", manufacturer: "LIFX", model: "Switch", last_seen: null, energy_role: null, helper: null }, capabilities: [capability] };

it("sends one complete device-owned configuration", async () => {
  const send = vi.fn();
  wrap(<ButtonConfigurationPanel device={device} onConfiguration={send} />);
  expect(screen.getByRole("region", { name: "Button feedback" })).toHaveTextContent("stored on the device");
  await userEvent.click(screen.getByRole("button", { name: "Strong" }));
  expect(send).toHaveBeenCalledWith(capability, { ...configuration, haptic_duration_ms: 160 });
});

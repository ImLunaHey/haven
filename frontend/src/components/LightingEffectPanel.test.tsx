import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Capability, Device, LightingEffect } from "../types";
import { wrap } from "../test/componentTestHarness";
import LightingEffectPanel from "./LightingEffectPanel";

const effect: LightingEffect = { mode: "off", speed_ms: 3_000, remaining_seconds: 0, direction: "forward", palette: [] };
const capability: Capability = { id: "effect", kind: "lighting_effect", name: "Firmware effect", writable: true, unit: null, value: effect, state_class: null, options: ["off", "move"], constraints: null };
const device: Device = { id: "strip", room_id: "lounge", name: "Strip", available: true, metadata: { protocol: "lifx", integration: "lifx", address: "lifx:strip:light", manufacturer: "LIFX", model: "Beam", last_seen: null, energy_role: null, helper: null }, capabilities: [capability] };

it("shows firmware-owned controls and sends a complete effect command", async () => {
  const send = vi.fn();
  wrap(<LightingEffectPanel device={device} onEffect={send} />);
  expect(screen.getByRole("region", { name: "Firmware effects" })).toHaveTextContent("Runs locally on the light");
  await userEvent.click(screen.getByRole("button", { name: "Move" }));
  expect(send).toHaveBeenCalledWith(capability, expect.objectContaining({ mode: "move", direction: "forward" }));
});


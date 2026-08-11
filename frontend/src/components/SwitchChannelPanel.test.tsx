import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Capability, Device } from "../types";
import { wrap } from "../test/componentTestHarness";
import SwitchChannelPanel from "./SwitchChannelPanel";

const channel = (id: string, name: string, value: boolean): Capability => ({ id, name, kind: "switch_channel", value, writable: true, unit: null, state_class: null, options: [], constraints: null });
const device: Device = { id: "switch", room_id: "lounge", name: "Wall switch", available: true, metadata: { protocol: "lifx", integration: "lifx", address: "lifx:switch:light", manufacturer: "LIFX", model: "Switch", last_seen: null, energy_role: null, helper: null }, capabilities: [channel("one", "Channel 1", true), channel("two", "Channel 2", false)] };

it("renders every independent channel and sends its inverse state", async () => {
  const send = vi.fn();
  wrap(<SwitchChannelPanel device={device} onCommand={send} />);
  expect(screen.getAllByRole("switch")).toHaveLength(2);
  expect(screen.getByRole("switch", { name: /Channel 1/ })).toHaveAttribute("aria-checked", "true");
  await userEvent.click(screen.getByRole("switch", { name: /Channel 2/ }));
  expect(send).toHaveBeenCalledWith(expect.objectContaining({ id: "two" }), true);
});

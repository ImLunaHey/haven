import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import type { Device } from "../types";
import LightingDevicePanel from "./LightingDevicePanel";
import { supportsLightingDevicePanel } from "./lightingDevicePanelCapabilities";

vi.mock("../api", () => ({ api: { command: vi.fn() } }));

const device: Device = {
  id: "fan-light", room_id: "lounge", name: "Ceiling fan", available: true,
  metadata: { protocol: "local", integration: "local", address: "local:fan", manufacturer: "Example", model: "Fan light", last_seen: "2026-08-11T00:00:00Z", energy_role: null, helper: null },
  capabilities: [
    { id: "power", name: "Power", kind: "switch", writable: true, unit: null, value: true, state_class: null, options: [], constraints: null },
    { id: "brightness", name: "Brightness", kind: "brightness", writable: true, unit: "%", value: 60, state_class: null, options: [], constraints: null },
    { id: "fan", name: "Fan", kind: "fan", writable: true, unit: null, value: true, state_class: null, options: [], constraints: null },
    { id: "mode", name: "Fan mode", kind: "fan_preset_mode", writable: true, unit: null, value: "Normal", state_class: null, options: ["Normal", "Breeze"], constraints: null },
    { id: "draw", name: "Power use", kind: "power", writable: false, unit: "W", value: 4.25, state_class: null, options: [], constraints: null },
  ],
};

it("renders a capability-driven lighting and fan console and sends commands", async () => {
  expect(supportsLightingDevicePanel(device)).toBe(true);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><LightingDevicePanel device={device} /></QueryClientProvider>);
  expect(screen.getByText("Light and airflow")).toBeInTheDocument();
  expect(screen.getByText("4.3W")).toBeInTheDocument();
  await userEvent.selectOptions(screen.getByRole("combobox", { name: "Ceiling fan Fan mode" }), "Breeze");
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("fan-light", "mode", "Breeze"));
});

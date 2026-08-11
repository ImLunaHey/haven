import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import type { Device } from "../types";
import RokuRemotePanel from "./RokuRemotePanel";

vi.mock("../api", () => ({ api: { command: vi.fn() } }));

const roku: Device = {
  id: "roku", room_id: "lounge", name: "Lounge Roku", available: true,
  metadata: { protocol: "roku", integration: "roku", address: "roku:abc", manufacturer: "Roku", model: "Ultra", last_seen: "2026-08-11T00:00:00Z", energy_role: null, helper: null },
  capabilities: [
    { id: "power", name: "Power", kind: "switch", writable: true, unit: null, value: true, state_class: null, options: [], constraints: null },
    { id: "playback", name: "Playback", kind: "media_state", writable: true, unit: null, value: "playing", state_class: null, options: ["play", "pause", "stop", "previous", "next"], constraints: null },
    { id: "source", name: "Application", kind: "media_source", writable: true, unit: null, value: "Netflix", state_class: null, options: ["Home", "Netflix", "YouTube"], constraints: null },
    { id: "remote", name: "Remote", kind: "remote_command", writable: true, unit: null, value: "idle", state_class: null, options: ["home", "select", "volume_up"], constraints: null },
    { id: "volume", name: "Volume buttons", kind: "text", writable: false, unit: null, value: "available", state_class: null, options: [], constraints: null },
  ],
};

it("sends navigation, app and volume commands through the backend", async () => {
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><RokuRemotePanel device={roku} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("button", { name: "Lounge Roku select" }));
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("roku", "remote", "select"));
  await userEvent.selectOptions(screen.getByRole("combobox", { name: "Lounge Roku application" }), "YouTube");
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("roku", "source", "YouTube"));
  await userEvent.click(screen.getByRole("button", { name: "Lounge Roku volume up" }));
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("roku", "remote", "volume_up"));
});

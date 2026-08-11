import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import type { Device } from "../types";
import MediaRemotePanel from "./MediaRemotePanel";

vi.mock("../api", () => ({ api: { command: vi.fn() } }));

const appleTv: Device = {
  id: "apple-tv", room_id: "lounge", name: "Lounge Apple TV", available: true,
  metadata: { protocol: "apple_tv", integration: "apple_tv", address: "apple-tv:abc", manufacturer: "Apple", model: "Apple TV 4K", last_seen: "2026-08-11T00:00:00Z", energy_role: null, helper: null },
  capabilities: [
    { id: "power", name: "Power", kind: "switch", writable: true, unit: null, value: true, state_class: null, options: [], constraints: null },
    { id: "playback", name: "Playback", kind: "media_state", writable: true, unit: null, value: "playing", state_class: null, options: ["play", "pause", "stop"], constraints: null },
    { id: "source", name: "Application", kind: "media_source", writable: true, unit: null, value: "Jellyfin", state_class: null, options: ["Jellyfin", "YouTube"], constraints: null },
    { id: "remote", name: "Remote", kind: "remote_command", writable: true, unit: null, value: "idle", state_class: null, options: ["home", "menu", "up", "down", "left", "right", "select", "volume_up"], constraints: null },
  ],
};

it("renders and sends only the media commands advertised by the device", async () => {
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><MediaRemotePanel device={appleTv} /></QueryClientProvider>);
  expect(screen.getByRole("region", { name: "Media remote control" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Lounge Apple TV info" })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Lounge Apple TV select" }));
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("apple-tv", "remote", "select"));
  await userEvent.click(screen.getByRole("button", { name: "Lounge Apple TV menu" }));
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("apple-tv", "remote", "menu"));
  await userEvent.selectOptions(screen.getByRole("combobox", { name: "Lounge Apple TV application" }), "YouTube");
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("apple-tv", "source", "YouTube"));
});

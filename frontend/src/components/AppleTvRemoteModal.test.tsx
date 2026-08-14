import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import type { Device } from "../types";
import AppleTvRemoteModal from "./AppleTvRemoteModal";

vi.mock("../api", () => ({ api: { command: vi.fn() } }));

const device: Device = {
  id: "apple-tv",
  room_id: "lounge",
  name: "Lounge Apple TV",
  available: true,
  metadata: { protocol: "apple_tv", integration: "apple_tv", address: "apple-tv:abc", manufacturer: "Apple", model: "Apple TV 4K", last_seen: null, energy_role: null, helper: null },
  capabilities: [
    { id: "power", name: "Power", kind: "switch", writable: true, unit: null, value: true, state_class: null, options: [], constraints: null },
    { id: "playback", name: "Playback", kind: "media_state", writable: true, unit: null, value: "playing", state_class: null, options: ["play", "pause"], constraints: null },
    { id: "remote", name: "Remote", kind: "remote_command", writable: true, unit: null, value: "idle", state_class: null, options: ["home", "menu", "up", "down", "left", "right", "select", "play_pause", "volume_down", "mute", "volume_up"], constraints: null },
  ],
};

it("behaves like a focused physical remote without device-detail controls", async () => {
  const onClose = vi.fn();
  vi.mocked(api.command).mockReset().mockResolvedValue(undefined);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><AppleTvRemoteModal device={device} onClose={onClose} /></QueryClientProvider>);

  expect(screen.getByRole("region", { name: "Lounge Apple TV remote" })).toBeInTheDocument();
  expect(screen.queryByRole("combobox")).not.toBeInTheDocument();
  expect(screen.queryByRole("slider")).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Lounge Apple TV select" }));
  await waitFor(() => expect(api.command).toHaveBeenCalledWith("apple-tv", "remote", "select"));
  await userEvent.click(screen.getByRole("button", { name: "Close" }));
  expect(onClose).toHaveBeenCalledOnce();
});

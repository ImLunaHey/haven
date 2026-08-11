import "../test/componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { Device, RadioStation } from "../types";
import { data, wrap } from "../test/componentTestHarness";
import RadioBrowserPanel from "./RadioBrowserPanel";

const renderer = {
  id: "renderer",
  room_id: data.home.rooms[0].id,
  name: "Lounge speaker",
  available: true,
  metadata: { protocol: "google_cast", integration: "google_cast" },
  capabilities: [
    { id: "source", kind: "media_source", name: "Source", writable: true, unit: null, value: "", state_class: null, options: [] },
    { id: "playback", kind: "media_state", name: "Playback", writable: true, unit: null, value: "stop", state_class: null, options: ["play", "pause", "stop"] },
  ],
} as Device;

const station: RadioStation = {
  id: "c76686ca-a8b9-4db9-9839-1470c9599623",
  name: "Haven FM",
  homepage: null,
  artwork_url: null,
  tags: ["ambient"],
  country: "United Kingdom",
  country_code: "GB",
  language: "english",
  codec: "MP3",
  bitrate_kbps: 192,
  votes: 12,
  click_count: 30,
};

describe("RadioBrowserPanel", () => {
  it("searches the real directory contract and resolves playback through the backend", async () => {
    vi.mocked(api.home).mockResolvedValueOnce({ ...data.home, rooms: data.home.rooms.map((room, index) => index === 0 ? { ...room, devices: [...room.devices, renderer] } : room) });
    vi.mocked(api.radioStations).mockResolvedValue([station]);
    vi.mocked(api.radioPlayback).mockResolvedValue({ url: "https://radio.example/live.mp3", mime_type: "audio/mpeg" });
    wrap(<RadioBrowserPanel />);
    expect(await screen.findByRole("heading", { name: "Haven FM" })).toBeInTheDocument();
    await waitFor(() => expect(screen.getByRole("combobox", { name: "Radio target renderer" })).toHaveValue("renderer"));
    await userEvent.type(screen.getByRole("textbox", { name: "Search radio stations" }), "ambient");
    await userEvent.click(screen.getByRole("button", { name: "Search" }));
    await waitFor(() => expect(api.radioStations).toHaveBeenCalledWith({ query: "ambient", limit: 24 }));
    await userEvent.click(screen.getByRole("button", { name: "Play Haven FM" }));
    await waitFor(() => expect(api.radioPlayback).toHaveBeenCalledWith(station.id));
    expect(api.command).toHaveBeenNthCalledWith(1, "renderer", "source", "https://radio.example/live.mp3");
    expect(api.command).toHaveBeenNthCalledWith(2, "renderer", "playback", "play");
  });

  it("browses facets without a manual refresh action", async () => {
    vi.mocked(api.radioStations).mockResolvedValue([station]);
    wrap(<RadioBrowserPanel />);
    await screen.findByRole("heading", { name: "Haven FM" });
    await userEvent.click(screen.getByRole("button", { name: "Pop" }));
    await waitFor(() => expect(api.radioStations).toHaveBeenCalledWith({ tag: "pop", limit: 24 }));
    expect(screen.queryByRole("button", { name: /refresh/i })).not.toBeInTheDocument();
  });
});

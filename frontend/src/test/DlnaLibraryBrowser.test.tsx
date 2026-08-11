import "./componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { api } from "../api";
import DlnaLibraryBrowser from "../components/DlnaLibraryBrowser";
import type { Device, DlnaObject } from "../types";
import { data, wrap } from "./componentTestHarness";

const renderer = {
  id: "renderer", room_id: data.home.rooms[0].id, name: "Lounge receiver", available: true,
  metadata: { protocol: "upnp", integration: "upnp" },
  capabilities: [
    { id: "source", kind: "media_source", name: "Media source", writable: true, unit: null, value: "", state_class: null, options: [] },
    { id: "playback", kind: "media_state", name: "Playback", writable: true, unit: null, value: "stop", state_class: null, options: ["play", "pause", "stop"] },
  ],
} as Device;
const track = { id: "track", parent_id: "0", title: "Midnight", kind: "audio", child_count: null, album_art_url: null, creator: null, artist: "Luna", album: "Home", resources: [{ url: "http://media.local/midnight.flac", protocol_info: "http-get:*:audio/flac:*", mime_type: "audio/flac", duration_seconds: 222, size_bytes: 1234 }] } as DlnaObject;

describe("DlnaLibraryBrowser", () => {
  it("browses a discovered server and starts a resource on a claimed renderer", async () => {
    vi.mocked(api.home).mockResolvedValueOnce({ ...data.home, rooms: data.home.rooms.map((room, index) => index === 0 ? { ...room, devices: [...room.devices, renderer] } : room) });
    vi.mocked(api.dlnaServers).mockResolvedValueOnce([{ id: "upnp:server", name: "Storage library", manufacturer: "Synology", model: "Media Server", search_capabilities: ["dc:title", "upnp:artist", "upnp:album"], sort_capabilities: ["dc:title"] }]);
    vi.mocked(api.dlnaBrowse).mockResolvedValue({ server_id: "upnp:server", object_id: "0", number_returned: 1, total_matches: 1, items: [track] });
    wrap(<DlnaLibraryBrowser />);
    expect(await screen.findByRole("option", { name: "Storage library" })).toBeInTheDocument();
    expect(await screen.findByRole("heading", { name: "Midnight" })).toBeInTheDocument();
    await waitFor(() => expect(screen.getByRole("combobox", { name: "DLNA target renderer" })).toHaveValue("renderer"));
    await userEvent.click(screen.getByRole("button", { name: "Play on renderer" }));
    await waitFor(() => expect(api.playDlnaResource).toHaveBeenCalledWith({ server_id: "upnp:server", renderer_id: "renderer", object_id: "track" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Search network library" }), "Midnight");
    await userEvent.click(screen.getByRole("button", { name: "Search" }));
    await waitFor(() => expect(api.dlnaBrowse).toHaveBeenCalledWith("upnp:server", "0", 0, 100, "Midnight", "default"));
  });
});

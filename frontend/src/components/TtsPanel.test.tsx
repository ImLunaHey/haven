import "../test/componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { Device } from "../types";
import { data, wrap } from "../test/componentTestHarness";
import TtsPanel from "./TtsPanel";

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

describe("TtsPanel", () => {
  it("previews speech and can route it through a capability-driven renderer", async () => {
    vi.mocked(api.home).mockResolvedValueOnce({ ...data.home, rooms: data.home.rooms.map((room, index) => index === 0 ? { ...room, devices: [...room.devices, renderer] } : room) });
    wrap(<TtsPanel />);

    expect(await screen.findByRole("heading", { name: "Say something naturally" })).toBeInTheDocument();
    await userEvent.clear(screen.getByRole("textbox", { name: "Announcement" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Announcement" }), "The washing is finished.");
    await userEvent.click(screen.getByRole("button", { name: "Generate preview" }));
    await waitFor(() => expect(api.synthesizeSpeech).toHaveBeenCalledWith(expect.objectContaining({ text: "The washing is finished.", language: "en-gb" })));
    expect(await screen.findByLabelText("Speech preview")).toBeInTheDocument();

    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Speech target renderer" }), "renderer");
    await userEvent.click(screen.getByRole("button", { name: "Speak on Lounge speaker" }));
    await waitFor(() => expect(api.command).toHaveBeenNthCalledWith(1, "renderer", "source", expect.stringContaining("/api/media/tts/audio/")));
    expect(api.command).toHaveBeenNthCalledWith(2, "renderer", "playback", "play");
  });

  it("explains opt-in configuration without offering a broken action", async () => {
    vi.mocked(api.googleTts).mockResolvedValueOnce({ enabled: false, default_language: "en", default_tld: "com", supported_languages: ["en"], suggested_tlds: ["com"], renderer_automation_ready: false });
    wrap(<TtsPanel />);
    expect(await screen.findByText(/google_translate.enabled/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Generate preview" })).toBeDisabled();
  });
});

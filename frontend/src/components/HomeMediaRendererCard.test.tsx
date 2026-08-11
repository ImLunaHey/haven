import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { Device } from "../types";
import HomeMediaRendererCard from "./HomeMediaRendererCard";

const device = {
  id: "renderer", room_id: "lounge", name: "Lounge receiver", available: true,
  metadata: { protocol: "upnp", integration: "upnp", manufacturer: "Denon", model: "AVR" },
  capabilities: [
    { id: "state", kind: "media_state", name: "Playback", writable: true, unit: null, value: "play", state_class: null, options: ["play", "pause", "stop"] },
    { id: "source", kind: "media_source", name: "Source", writable: true, unit: null, value: "http://media.local/movie.mp4", state_class: null, options: [] },
    { id: "position", kind: "media_position", name: "Position", writable: false, unit: "s", value: 25, state_class: null, options: [] },
    { id: "duration", kind: "duration", name: "Duration", writable: false, unit: "s", value: 100, state_class: null, options: [] },
    { id: "title", kind: "media_title", name: "Title", writable: false, unit: null, value: "Arrival", state_class: null, options: [] },
    { id: "artist", kind: "media_artist", name: "Artist", writable: false, unit: null, value: "Jóhann Jóhannsson", state_class: null, options: [] },
  ],
} as Device;

describe("HomeMediaRendererCard", () => {
  it("renders local source, playback state and rich transport controls", () => {
    render(<QueryClientProvider client={new QueryClient()}><HomeMediaRendererCard device={device} /></QueryClientProvider>);
    expect(screen.getByRole("heading", { name: "Lounge receiver" })).toBeInTheDocument();
    expect(screen.getByText("media.local/movie.mp4")).toBeInTheDocument();
    expect(screen.getByText("Arrival")).toBeInTheDocument();
    expect(screen.getByText("Jóhann Jóhannsson")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Lounge receiver pause" })).toBeInTheDocument();
  });
});

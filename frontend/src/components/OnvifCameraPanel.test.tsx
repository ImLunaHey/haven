import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import OnvifCameraPanel from "./OnvifCameraPanel";

vi.mock("../api", () => ({ api: { onvifCameraDetails: vi.fn(), onvifPtz: vi.fn() } }));

describe("OnvifCameraPanel", () => {
  afterEach(cleanup);
  beforeEach(() => {
    vi.mocked(api.onvifPtz).mockReset().mockResolvedValue();
    vi.mocked(api.onvifCameraDetails).mockReset().mockResolvedValue({ camera_id: "onvif:front", media_service_version: "media2", manufacturer: "Acme", model: "PTZ One", firmware_version: "1.2", serial_number: "ABC", hardware_id: "HW", events_supported: true, event_connected: true, ptz_supported: true, snapshot_available: true, stream_available: true, recording_supported: true, recording_search_supported: true, recording_search_complete: true, replay_supported: true, recordings: [{ id: "opaque-id", name: "Front archive", location: "Entrance", description: null, content: "Entry archive", maximum_retention_time: "P30D", earliest_recording: null, latest_recording: null, status: "recording", tracks: [{ kind: "video", description: "Main stream", data_from: null, data_to: null }] }], imaging: null, profiles: [{ token: "main", name: "Main", encoding: "H264", width: 1920, height: 1080, frame_rate: 25, has_microphone: true, has_speaker: false, has_ptz: true, selected: true }], presets: [{ token: "door", name: "Front Door" }] });
  });

  it("shows negotiated services and sends bounded PTZ commands", async () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
    render(<QueryClientProvider client={client}><OnvifCameraPanel cameraId="onvif:front" /></QueryClientProvider>);
    expect(await screen.findByText("Events live")).toBeInTheDocument();
    expect(screen.getByText("Media 2")).toBeInTheDocument();
    expect(screen.getByText("Front archive")).toBeInTheDocument();
    expect(screen.getByText("H264 · 1920×1080 · 25fps")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Move camera up" }));
    await waitFor(() => expect(api.onvifPtz).toHaveBeenCalledWith("onvif:front", { command: "continuous", pan: 0, tilt: 0.6, zoom: null, duration_ms: 500 }));
  });
});

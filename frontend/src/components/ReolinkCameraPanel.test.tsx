import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import ReolinkCameraPanel from "./ReolinkCameraPanel";

vi.mock("../api", () => ({ api: { reolinkCameraDetails: vi.fn() } }));

describe("ReolinkCameraPanel", () => {
  afterEach(cleanup);
  beforeEach(() => {
    vi.mocked(api.reolinkCameraDetails).mockReset().mockResolvedValue({
      camera_id: "reolink:nvr:uid-front",
      events_supported: true,
      event_connected: true,
      stream_available: true,
      recording_search_complete: true,
      recordings: [{ id: "0795edb8-e2ed-5f14-84c6-5a87bb1d204d", started_at: "2026-08-15T10:00:00Z", ended_at: "2026-08-15T10:02:00Z", size_bytes: 12_582_912, width: 2560, height: 1440, stream: "main" }],
    });
  });

  it("shows renewable event health and starts private retained playback", async () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(<QueryClientProvider client={client}><ReolinkCameraPanel cameraId="reolink:nvr:uid-front" /></QueryClientProvider>);
    expect(await screen.findByText("Events live")).toBeInTheDocument();
    expect(screen.getByText("120s · 2560×1440 · 12.0 MiB")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: /Replay recording from/ }));
    expect(screen.getByLabelText(/recorded replay/)).toHaveAttribute("src", "/api/cameras/reolink%3Anvr%3Auid-front/reolink/recordings/0795edb8-e2ed-5f14-84c6-5a87bb1d204d");
    await userEvent.click(screen.getByRole("button", { name: /Stop recording from/ }));
    expect(screen.queryByLabelText(/recorded replay/)).not.toBeInTheDocument();
  });
});

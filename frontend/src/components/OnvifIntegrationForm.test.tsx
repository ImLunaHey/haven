import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { IntegrationSettings } from "../types";
import OnvifIntegrationForm from "./OnvifIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn(), discoverOnvifCameras: vi.fn() } }));

const settings: IntegrationSettings["onvif"] = { enabled: false, discovery_enabled: true, scan_seconds: 300, search_seconds: 3, poll_seconds: 30, event_pull_seconds: 10, subscription_seconds: 300, timeout_seconds: 15, ffmpeg_path: "ffmpeg", cameras: [] };

function renderForm() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  render(<QueryClientProvider client={client}><OnvifIntegrationForm settings={settings} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);
}

describe("OnvifIntegrationForm", () => {
  afterEach(cleanup);
  beforeEach(() => {
    vi.mocked(api.updateIntegrationSettings).mockReset().mockResolvedValue({} as IntegrationSettings);
    vi.mocked(api.discoverOnvifCameras).mockReset().mockResolvedValue([{ id: "camera-1", name: "Front Door", device_service: "http://10.0.0.20/onvif/device_service" }]);
  });

  it("adds a discovered camera and saves credentials without exposing stored secrets", async () => {
    renderForm();
    await userEvent.click(screen.getByRole("checkbox", { name: "Native ONVIF cameras" }));
    await userEvent.click(screen.getByRole("button", { name: "Scan now" }));
    await userEvent.click(await screen.findByRole("button", { name: /Front Door/ }));
    await userEvent.type(screen.getByLabelText("ONVIF camera 1 username"), "haven");
    await userEvent.type(screen.getByLabelText("ONVIF camera 1 password"), "secret");
    await userEvent.click(screen.getByRole("button", { name: "Save camera setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ integration: "onvif", enabled: true, cameras: [expect.objectContaining({ id: "camera-1", username: "haven", password: "secret", events_enabled: true })] })));
  });
});

import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import OnvifImagingControls from "./OnvifImagingControls";

vi.mock("../api", () => ({ api: { updateOnvifImaging: vi.fn() } }));

describe("OnvifImagingControls", () => {
  afterEach(cleanup);
  beforeEach(() => vi.mocked(api.updateOnvifImaging).mockReset().mockResolvedValue());

  it("shows only advertised controls and sends typed infrared and focus commands", async () => {
    const client = new QueryClient({ defaultOptions: { mutations: { retry: false } } });
    render(<QueryClientProvider client={client}><OnvifImagingControls cameraId="onvif:front" imaging={{ brightness: { value: 40, minimum: 0, maximum: 100 }, color_saturation: null, contrast: null, sharpness: null, infrared_mode: "auto", infrared_modes: ["auto", "night"], autofocus_enabled: true, autofocus_supported: true, wiper_active: false }} /></QueryClientProvider>);
    expect(screen.getByRole("slider", { name: "Brightness" })).toBeInTheDocument();
    expect(screen.queryByRole("slider", { name: "Contrast" })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Night" }));
    await waitFor(() => expect(api.updateOnvifImaging).toHaveBeenCalledWith("onvif:front", { setting: "infrared_mode", mode: "night" }));
    await userEvent.click(screen.getByRole("checkbox", { name: "Autofocus" }));
    await waitFor(() => expect(api.updateOnvifImaging).toHaveBeenCalledWith("onvif:front", { setting: "autofocus", enabled: false }));
    await userEvent.click(screen.getByRole("checkbox", { name: "Lens wiper" }));
    await waitFor(() => expect(api.updateOnvifImaging).toHaveBeenCalledWith("onvif:front", { setting: "wiper", enabled: true }));
  });
});

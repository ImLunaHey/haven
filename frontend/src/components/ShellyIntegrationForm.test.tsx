import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { IntegrationSettings } from "../types";
import ShellyIntegrationForm from "./ShellyIntegrationForm";

vi.mock("../api", () => ({
  api: {
    discoverShellyDevices: vi.fn(),
    updateIntegrationSettings: vi.fn(),
  },
}));

const settings: IntegrationSettings["shelly"] = {
  enabled: false,
  poll_seconds: 15,
  timeout_seconds: 8,
  devices: [],
};

describe("ShellyIntegrationForm", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.discoverShellyDevices).mockReset().mockResolvedValue([
      {
        id: "shelly1pm-aabbcc",
        name: "Kitchen relay",
        base_url: "http://10.0.0.42",
        model: "SHSW-PM",
        generation: 1,
      },
    ]);
    vi.mocked(api.updateIntegrationSettings).mockReset().mockResolvedValue({} as IntegrationSettings);
  });

  it("claims a discovered Gen1 device into hot-reloaded settings", async () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
    render(<QueryClientProvider client={client}><ShellyIntegrationForm settings={settings} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);

    await userEvent.click(await screen.findByRole("button", { name: "Use Kitchen relay" }));
    expect(screen.getByDisplayValue("http://10.0.0.42")).toBeInTheDocument();
    expect(screen.getByText("Gen 1")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("checkbox", { name: "Native Shelly" }));
    await userEvent.click(screen.getByRole("button", { name: "Save Shelly setup" }));

    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "shelly",
      enabled: true,
      poll_seconds: 15,
      timeout_seconds: 8,
      devices: [{
        id: "shelly1pm-aabbcc",
        name: "Kitchen relay",
        base_url: "http://10.0.0.42",
        password: null,
        verify_tls: true,
      }],
    }));
  });
});

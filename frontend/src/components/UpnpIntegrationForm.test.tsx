import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { IntegrationSettings } from "../types";
import UpnpIntegrationForm from "./UpnpIntegrationForm";

vi.mock("../api", () => ({
  api: { updateIntegrationSettings: vi.fn() },
}));

const settings: IntegrationSettings["upnp"] = {
  enabled: false,
  scan_seconds: 300,
  search_seconds: 3,
  timeout_seconds: 5,
};

describe("UpnpIntegrationForm", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.updateIntegrationSettings).mockReset().mockResolvedValue({} as IntegrationSettings);
  });

  it("enables automatic discovery and explains event-driven updates", async () => {
    const client = new QueryClient({ defaultOptions: { mutations: { retry: false } } });
    render(<QueryClientProvider client={client}><UpnpIntegrationForm settings={settings} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);

    expect(screen.getByText("Live GENA events")).toBeInTheDocument();
    expect(screen.getByText("Immediate state refresh")).toBeInTheDocument();
    expect(screen.getByText("Xbox 360 presence")).toBeInTheDocument();
    expect(screen.getByText("Power and availability")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("checkbox", { name: "Automatic UPnP discovery" }));
    await userEvent.clear(screen.getByLabelText("UPnP rescan interval"));
    await userEvent.type(screen.getByLabelText("UPnP rescan interval"), "120");
    await userEvent.click(screen.getByRole("button", { name: "Save UPnP setup" }));

    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "upnp",
      enabled: true,
      scan_seconds: 120,
      search_seconds: 3,
      timeout_seconds: 5,
    }));
  });
});

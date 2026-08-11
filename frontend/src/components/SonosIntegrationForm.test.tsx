import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { IntegrationSettings } from "../types";
import SonosIntegrationForm from "./SonosIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));

const settings: IntegrationSettings["sonos"] = { enabled: false, scan_seconds: 60, search_seconds: 3, poll_seconds: 10, timeout_seconds: 5 };

describe("SonosIntegrationForm", () => {
  afterEach(cleanup);
  beforeEach(() => vi.mocked(api.updateIntegrationSettings).mockReset().mockResolvedValue({} as IntegrationSettings));

  it("saves bounded native discovery and state timing", async () => {
    render(<QueryClientProvider client={new QueryClient()}><SonosIntegrationForm settings={settings} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);
    expect(screen.getByText("Queues & favourites")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("checkbox", { name: "Native Sonos control" }));
    await userEvent.clear(screen.getByLabelText("Sonos state interval"));
    await userEvent.type(screen.getByLabelText("Sonos state interval"), "15");
    await userEvent.click(screen.getByRole("button", { name: "Save Sonos setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "sonos", enabled: true, scan_seconds: 60, search_seconds: 3, poll_seconds: 15, timeout_seconds: 5 }));
  });
});

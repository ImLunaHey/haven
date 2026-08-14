import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { DialogManagerProvider } from "@lucid-softworks/dialog-manager";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import MatterCommissioningPanel from "../components/MatterCommissioningPanel";
import type { MatterCommissioningStatus } from "../types";

vi.mock("../api", () => ({
  api: {
    matterCommissioning: vi.fn(),
    discoverMatterDevices: vi.fn(),
    commissionMatterDevice: vi.fn(),
  },
}));

const ready: MatterCommissioningStatus = {
  enabled: true,
  state: "ready",
  detail: "Local fabric is ready.",
  commissioned_nodes: [],
  production_attestation: true,
  supports_ip: true,
  supports_ble: true,
  thread_credentials_configured: true,
  wifi_credentials_configured: false,
  live_subscriptions: 0,
  required_subscriptions: 0,
  recording_healthy: true,
};

function renderPanel() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <DialogManagerProvider><MatterCommissioningPanel /></DialogManagerProvider>
    </QueryClientProvider>,
  );
}

describe("MatterCommissioningPanel", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.matterCommissioning).mockReset().mockResolvedValue(ready);
    vi.mocked(api.discoverMatterDevices).mockReset().mockResolvedValue([]);
    vi.mocked(api.commissionMatterDevice).mockReset().mockResolvedValue({
      ...ready,
      commissioned_nodes: [
        {
          node_id: "00000000DEADBEEF",
          fabric_id: "0000000000000001",
          vendor_id: 123,
          product_id: 456,
          label: "Hallway sensor",
        },
      ],
    });
  });

  it("offers only configured transports and commissions through the backend", async () => {
    renderPanel();
    await userEvent.click(await screen.findByRole("button", { name: "Add a Matter device" }));
    expect(screen.getByText("Turn On Pairing Mode")).toBeInTheDocument();
    expect(screen.getByText(/Apple Home stays connected/)).toBeInTheDocument();
    const path = screen.getByLabelText("Pairing path");
    expect(screen.getByRole("option", { name: /New Thread device/ })).toBeInTheDocument();
    expect(screen.queryByRole("option", { name: /New Wi-Fi device/ })).not.toBeInTheDocument();

    await userEvent.type(screen.getByLabelText("Device name"), "Hallway sensor");
    await userEvent.type(screen.getByLabelText("QR or manual pairing code"), "1234-567-8901");
    await userEvent.selectOptions(path, "ble_thread");
    await userEvent.click(screen.getByRole("button", { name: "Add device" }));

    await waitFor(() =>
      expect(api.commissionMatterDevice).toHaveBeenCalledWith({
        setup_code: "1234-567-8901",
        label: "Hallway sensor",
        transport: "ble_thread",
      }),
    );
    expect(await screen.findByText("DEADBEEF")).toBeInTheDocument();
  });

  it("does not expose a fake form when the controller is disabled", async () => {
    vi.mocked(api.matterCommissioning).mockResolvedValue({
      ...ready,
      enabled: false,
      state: "disabled",
      detail: "Enable Matter in haven.toml.",
    });
    renderPanel();
    await userEvent.click(await screen.findByRole("button", { name: "Add a Matter device" }));
    expect(await screen.findByText("Enable Matter in haven.toml.")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Add device" })).not.toBeInTheDocument();
  });

  it("shows recording degradation separately from fabric readiness", async () => {
    vi.mocked(api.matterCommissioning).mockResolvedValue({
      ...ready,
      detail: "Matter fabric is ready, but only 0 of 2 device recording subscriptions are live.",
      commissioned_nodes: [
        { node_id: "1", fabric_id: "1", vendor_id: null, product_id: null, label: "Socket" },
        { node_id: "2", fabric_id: "1", vendor_id: null, product_id: null, label: "Sensor" },
      ],
      live_subscriptions: 0,
      required_subscriptions: 2,
      recording_healthy: false,
    });
    renderPanel();
    await userEvent.click(await screen.findByRole("button", { name: "Add a Matter device" }));
    expect(await screen.findByText(/only 0 of 2 device recording subscriptions/)).toBeInTheDocument();
    expect(screen.getAllByText("recording degraded")).not.toHaveLength(0);
  });
});

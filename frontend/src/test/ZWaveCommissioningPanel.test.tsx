import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import ZWaveBackupControls from "../components/ZWaveBackupControls";
import ZWaveCommissioningPanel from "../components/ZWaveCommissioningPanel";
import type { ZWaveControllerStatus } from "../types";

vi.mock("../api", () => ({ api: {
  zWaveController: vi.fn(),
  operateZWave: vi.fn(),
  zWaveBackupStatus: vi.fn(),
  createZWaveBackup: vi.fn(),
  exportZWaveBackup: vi.fn(),
  restoreZWaveBackup: vi.fn(),
} }));

const ready: ZWaveControllerStatus = {
  enabled: true,
  state: "ready",
  serial_port: "/dev/ttyACM0",
  driver_version: "15.27.0",
  home_id: "A1B2C3D4",
  controller_node_id: 1,
  nodes: [{ node_id: 7, name: "Laundry leak sensor", manufacturer: "Example", model: "Safe 700", firmware_version: "1.2", ready: true, secure: true }],
  backup_available: true,
  detail: "Connected locally with 1 node.",
};

function renderWithQuery(node: ReactNode) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  return render(<QueryClientProvider client={client}>{node}</QueryClientProvider>);
}

describe("Z-Wave setup", () => {
  afterEach(cleanup);
  beforeEach(() => {
    vi.mocked(api.zWaveController).mockReset().mockResolvedValue(ready);
    vi.mocked(api.operateZWave).mockReset().mockResolvedValue(ready);
    vi.mocked(api.zWaveBackupStatus).mockReset().mockResolvedValue({ available: true, created_at: "2026-08-09T20:00:00Z", bytes: 4096 });
    vi.mocked(api.createZWaveBackup).mockReset().mockResolvedValue({ available: true, created_at: "2026-08-09T20:00:00Z", bytes: 4096 });
    vi.mocked(api.exportZWaveBackup).mockReset().mockResolvedValue(new Blob(["backup"]));
    vi.mocked(api.restoreZWaveBackup).mockReset().mockResolvedValue(ready);
  });

  it("starts S2 inclusion and manages an interviewed node", async () => {
    renderWithQuery(<ZWaveCommissioningPanel />);
    expect(await screen.findByText("Laundry leak sensor")).toBeInTheDocument();
    await userEvent.type(screen.getByLabelText("Z-Wave S2 PIN"), "12345");
    await userEvent.click(screen.getByRole("button", { name: "Pair" }));
    await waitFor(() => expect(api.operateZWave).toHaveBeenCalledWith({ operation: "start_inclusion", pin: "12345" }));
    await userEvent.click(screen.getByRole("button", { name: "Ping Laundry leak sensor" }));
    await waitFor(() => expect(api.operateZWave).toHaveBeenCalledWith({ operation: "ping", node_id: 7 }));
  });

  it("provisions a SmartStart QR payload locally", async () => {
    renderWithQuery(<ZWaveCommissioningPanel />);
    const code = "9001020304050607080910111213141516171819";
    await userEvent.type(await screen.findByLabelText("Z-Wave SmartStart code"), code);
    await userEvent.click(screen.getByRole("button", { name: "Provision" }));
    await waitFor(() => expect(api.operateZWave).toHaveBeenCalledWith({ operation: "provision_smartstart", qr_code: code }));
  });

  it("requires explicit confirmation before restoring controller NVM", async () => {
    renderWithQuery(<ZWaveBackupControls />);
    await screen.findByText(/Encrypted controller backup/);
    const file = new File(["{}"], "network.json", { type: "application/json" });
    await userEvent.upload(screen.getByLabelText("Choose Z-Wave backup"), file);
    const restoreButton = screen.getByRole("button", { name: "Restore controller" });
    expect(restoreButton).toBeDisabled();
    await userEvent.type(screen.getByLabelText("Z-Wave restore confirmation"), "RESTORE Z-WAVE NETWORK");
    await userEvent.click(restoreButton);
    await waitFor(() => expect(api.restoreZWaveBackup).toHaveBeenCalledWith(file));
  });
});

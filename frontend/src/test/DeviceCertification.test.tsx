import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { AppData } from "../appTypes";
import DeviceAcceptanceModal from "../components/DeviceAcceptanceModal";
import DeviceCertificationPanel from "../components/DeviceCertificationPanel";
import CertificationsPage from "../pages/CertificationsPage";
import type { Device, DeviceCertification, Room } from "../types";

vi.mock("../api", () => ({
  api: {
    certifications: vi.fn(),
    deviceCertification: vi.fn(),
    runDeviceCertification: vi.fn(),
  },
}));

const device: Device = {
  id: "device-1",
  room_id: "room-1",
  name: "Bathroom humidity",
  available: true,
  metadata: { protocol: "bthome_v2", integration: "bluetooth", address: "AA:BB", manufacturer: "Shelly", model: "BLU H&T", last_seen: new Date().toISOString(), energy_role: null },
  capabilities: [{ id: "humidity", kind: "humidity", name: "Humidity", writable: false, unit: "%", value: 58, state_class: "measurement", options: [] }],
};
const room: Room = { id: "room-1", area_id: null, name: "Bathroom", devices: [device] };
const result: DeviceCertification = {
  id: "cert-1",
  device_id: device.id,
  device_name: device.name,
  room_name: room.name,
  manufacturer: "Shelly",
  model: "BLU H&T",
  protocol: "bthome_v2",
  firmware: null,
  state: "needs_evidence",
  completed_at: new Date().toISOString(),
  checks: [
    { id: "identity", label: "Product identity", status: "passed", detail: "Known product." },
    { id: "firmware", label: "Firmware visibility", status: "needs_evidence", detail: "Waiting for firmware." },
  ],
};
const data: AppData = { home: { id: "home", name: "My Home", areas: [], rooms: [room], services: [] }, scenes: [], automations: [] };

function wrap(node: ReactNode) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  return render(<QueryClientProvider client={client}>{node}</QueryClientProvider>);
}

describe("device certification", () => {
  afterEach(cleanup);
  beforeEach(() => {
    vi.mocked(api.certifications).mockReset().mockResolvedValue([result]);
    vi.mocked(api.deviceCertification).mockReset().mockResolvedValue(result);
    vi.mocked(api.runDeviceCertification).mockReset().mockResolvedValue(result);
  });

  it("shows recorded evidence and reruns read-only checks", async () => {
    wrap(<DeviceCertificationPanel deviceId={device.id} />);
    expect(await screen.findByText("Product identity")).toBeInTheDocument();
    expect(screen.getByText("More live evidence needed")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Run again" }));
    await waitFor(() => expect(api.runDeviceCertification).toHaveBeenCalledWith(device.id));
  });

  it("guides a newly claimed device from evidence into automation", async () => {
    const onAutomate = vi.fn();
    wrap(<DeviceAcceptanceModal device={device} room={room} onAutomate={onAutomate} onClose={vi.fn()} />);
    expect(screen.getByRole("dialog", { name: /Bathroom humidity joined Bathroom/ })).toBeInTheDocument();
    await userEvent.click(await screen.findByRole("button", { name: "Choose routines" }));
    expect(onAutomate).toHaveBeenCalledOnce();
  });

  it("summarises installation evidence for every device", async () => {
    wrap(<CertificationsPage data={data} />);
    expect(await screen.findByText("Installation evidence")).toBeInTheDocument();
    expect(await screen.findByText("Needs evidence")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: `Run acceptance checks for ${device.name}` }));
    expect(api.runDeviceCertification).toHaveBeenCalledWith(device.id);
  });
});

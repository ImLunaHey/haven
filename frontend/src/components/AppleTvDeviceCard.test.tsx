import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { api } from "../api";
import type { AppleTvDevice } from "../types";
import AppleTvDeviceCard from "./AppleTvDeviceCard";

vi.mock("../api", () => ({ api: { startAppleTvPairing: vi.fn(), finishAppleTvPairing: vi.fn(), forgetAppleTv: vi.fn() } }));

const device: AppleTvDevice = {
  identifier: "62:A2:05:BD:7F:77",
  identifiers: ["62:A2:05:BD:7F:77"],
  name: "Lounge room",
  address: "10.0.0.37",
  model: "Apple TV 4K (gen 3)",
  model_id: "AppleTV14,1",
  operating_system: "tvos",
  version: "26.6",
  build: null,
  mac: "62:A2:05:BD:7F:77",
  deep_sleep: false,
  services: [{ protocol: "companion", identifier: null, port: 49152, pairing: "mandatory", paired: false }],
  required_pairing_protocols: ["companion"],
  paired: false,
};

beforeEach(() => {
  vi.mocked(api.startAppleTvPairing).mockReset().mockResolvedValue({ session_id: "pair-1", protocol: "companion", device_provides_pin: true });
  vi.mocked(api.finishAppleTvPairing).mockReset().mockResolvedValue({ paired: true, remaining_protocols: [] });
  vi.mocked(api.forgetAppleTv).mockReset().mockResolvedValue(undefined);
});

it("guides the owner through the PIN shown by Apple TV", async () => {
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><AppleTvDeviceCard device={device} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("button", { name: "Start Remote pairing" }));
  await waitFor(() => expect(api.startAppleTvPairing).toHaveBeenCalledWith({ identifier: device.identifier, protocol: "companion" }));
  expect(await screen.findByText(/should now show a PIN for Haven \(Remote\)/)).toBeInTheDocument();
  await userEvent.type(screen.getByRole("textbox", { name: "Lounge room pairing PIN" }), "2482");
  await userEvent.click(screen.getByRole("button", { name: "Complete pairing" }));
  await waitFor(() => expect(api.finishAppleTvPairing).toHaveBeenCalledWith({ session_id: "pair-1", pin: "2482" }));
});

it("uses human-readable names for Apple TV pairing roles", () => {
  const { container } = render(
    <QueryClientProvider client={new QueryClient()}>
      <AppleTvDeviceCard device={{
        ...device,
        required_pairing_protocols: ["companion", "airplay", "raop"],
        services: [
          ...device.services,
          { protocol: "airplay", identifier: device.identifier, port: 7000, pairing: "mandatory", paired: false },
          { protocol: "raop", identifier: device.identifier, port: 7001, pairing: "mandatory", paired: false },
        ],
      }} />
    </QueryClientProvider>,
  );

  expect(within(container).getByRole("button", { name: "Start Remote pairing" })).toBeInTheDocument();
  expect(within(container).getByRole("button", { name: "Start AirPlay pairing" })).toBeInTheDocument();
  expect(within(container).getByRole("button", { name: "Start Audio pairing" })).toBeInTheDocument();
  expect(within(container).getByText("Apple TV entry: Haven (Remote)")).toBeInTheDocument();
  expect(within(container).getByText("Apple TV entry: Haven (AirPlay)")).toBeInTheDocument();
  expect(within(container).getByText("Apple TV entry: Haven (Audio)")).toBeInTheDocument();
});

it("does not offer to forget a device that needs no stored credentials", () => {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <AppleTvDeviceCard
        device={{
          ...device,
          paired: true,
          required_pairing_protocols: [],
          services: [{ protocol: "airplay", identifier: device.identifier, port: 7000, pairing: "notneeded", paired: false }],
        }}
      />
    </QueryClientProvider>,
  );

  expect(screen.getByText("Ready to control")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Remove pairings" })).not.toBeInTheDocument();
});

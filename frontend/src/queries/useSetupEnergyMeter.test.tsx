import { act, renderHook, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { EnergyMeterTopology } from "../types";
import { queryKeys } from "./queryKeys";
import { useSetupEnergyMeter } from "./useSetupEnergyMeter";

vi.mock("../api", () => ({
  api: { setupEnergyMeter: vi.fn() },
}));

const topology: EnergyMeterTopology = {
  config_writable: true,
  meters: [],
  links: [],
  setups: [],
  quality: [],
  coverage: {
    score_percent: 100,
    live_measured_percent: 100,
    modelled_percent: 0,
    recording_coverage_percent: 100,
    assigned_percent: 100,
    unknown_power_w: 0,
    issues: [],
  },
};

describe("useSetupEnergyMeter", () => {
  it("invalidates every cached meter detail after setup changes", async () => {
    const client = new QueryClient({
      defaultOptions: { mutations: { retry: false }, queries: { retry: false } },
    });
    const invalidate = vi.spyOn(client, "invalidateQueries");
    vi.mocked(api.setupEnergyMeter).mockResolvedValue(topology);
    const wrapper = ({ children }: { children: ReactNode }) => (
      <QueryClientProvider client={client}>{children}</QueryClientProvider>
    );
    const { result } = renderHook(() => useSetupEnergyMeter(), { wrapper });

    await act(async () => {
      await result.current.mutateAsync({
        deviceId: "office-meter",
        input: { placement: "appliance", label: "Office", parent_device_id: null },
      });
    });

    await waitFor(() => {
      expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.energyMeterDetailRoot });
    });
    expect(client.getQueryData(queryKeys.energyMeterTopology)).toEqual(topology);
  });
});

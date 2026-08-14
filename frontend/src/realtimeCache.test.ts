import { QueryClient } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import type { AppData } from "./appTypes";
import { queryKeys } from "./queries/queryKeys";
import { applyRealtimeEvent } from "./realtimeCache";

function policyClient() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return { client, invalidate: vi.spyOn(client, "invalidateQueries") };
}

describe("realtime cache policy", () => {
  it("invalidates every live network aggregate", () => {
    const { client, invalidate } = policyClient();

    applyRealtimeEvent(client, { type: "network_changed" }, vi.fn());

    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.networkOverview });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.upnpGateways });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.energyOverview });
  });

  it("routes environmental and controller snapshots to their domain roots", () => {
    const { client, invalidate } = policyClient();

    applyRealtimeEvent(client, { type: "weather_changed" }, vi.fn());
    applyRealtimeEvent(client, { type: "sun_changed" }, vi.fn());
    applyRealtimeEvent(client, { type: "apple_tv_changed" }, vi.fn());

    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.weatherRoot });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.sun });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.appleTvController });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.integrationControllers });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.nativeDiscovery });
  });

  it("updates a capability in place and refreshes its energy aggregates", () => {
    const { client, invalidate } = policyClient();
    const data: AppData = {
      home: {
        id: "home",
        name: "Home",
        areas: [],
        services: [],
        rooms: [{
          id: "office",
          area_id: null,
          name: "Office",
          devices: [{
            id: "office-meter",
            room_id: "office",
            name: "Office meter",
            available: true,
            capabilities: [{ id: "office-power", kind: "power", name: "Power", writable: false, unit: "W", value: 20, state_class: "measurement", options: [] }],
            metadata: { protocol: "local", integration: "energy", address: null, manufacturer: null, model: null, last_seen: null, energy_role: "load" },
          }],
        }],
      },
      scenes: [],
      automations: [],
    };
    client.setQueryData(queryKeys.homeShell, data);

    applyRealtimeEvent(client, {
      type: "state_changed",
      event: {
        event_id: "reading-2",
        device_id: "office-meter",
        capability_id: "office-power",
        value: 42,
        timestamp: "2026-08-14T21:00:00Z",
        source: "local",
      },
    }, vi.fn());

    const updated = client.getQueryData<AppData>(queryKeys.homeShell);
    expect(updated?.home.rooms[0].devices[0].capabilities[0].value).toBe(42);
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.deviceDetail("office-meter") });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.energyOverview });
    expect(invalidate).not.toHaveBeenCalledWith({ queryKey: queryKeys.homeShell });
  });

  it("surfaces alert notices and refreshes notification activity", () => {
    const { client, invalidate } = policyClient();
    const showNotice = vi.fn();

    applyRealtimeEvent(client, {
      type: "alert_created",
      id: "alert-1",
      message: "Office is too warm",
      timestamp: "2026-08-14T21:00:00Z",
    }, showNotice);

    expect(showNotice).toHaveBeenCalledWith("Office is too warm");
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.notifications });
    expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.activity });
  });
});

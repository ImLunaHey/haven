import { useCallback, useEffect, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import type { AppData } from "../appTypes";
import type { RealtimeEvent } from "../types";
import { queryKeys } from "../queries/queryKeys";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
export default function useAppData(enabled = true) {
  const queryClient = useQueryClient();
  const { data, isError, refetch } = useHomeShellQuery(enabled);
  const [connected, setConnected] = useState(false);
  const [notice, setNotice] = useState("");
  const load = useCallback(async () => {
    await refetch();
  }, [refetch]);
  useEffect(() => {
    if (!enabled) {
      setConnected(false);
      return;
    }
    let disposed = false;
    let reconnectTimer: number | undefined;
    let ws: WebSocket | undefined;
    const handleMessage = (m: MessageEvent) => {
      const e = JSON.parse(m.data) as RealtimeEvent;
      if (e.type === "state_changed" && "event" in e) {
        const event = e.event;
        const current = queryClient.getQueryData<AppData>(queryKeys.homeShell);
        const changedCapability = current
          ? [...current.home.rooms.flatMap((room) => room.devices), ...current.home.services]
          .flatMap((device) => device.capabilities)
          .find((capability) => capability.id === event.capability_id)
          : undefined;
        queryClient.setQueryData<AppData>(queryKeys.homeShell, (old) =>
          old
            ? {
                ...old,
                home: {
                  ...old.home,
                  rooms: old.home.rooms.map((r) => ({
                    ...r,
                    devices: r.devices.map((d) =>
                      d.id === event.device_id
                        ? {
                            ...d,
                            capabilities: d.capabilities.map((c) =>
                              c.id === event.capability_id
                                ? { ...c, value: event.value }
                                : c,
                            ),
                          }
                        : d,
                    ),
                  })),
                  services: old.home.services.map((device) =>
                    device.id === event.device_id
                      ? { ...device, capabilities: device.capabilities.map((capability) => capability.id === event.capability_id ? { ...capability, value: event.value } : capability) }
                      : device,
                  ),
                },
              }
            : old,
        );
        void queryClient.invalidateQueries({
          queryKey: queryKeys.deviceDetail(event.device_id),
        });
        if (
          changedCapability &&
          ["power", "energy", "battery", "energy_storage"].includes(
            changedCapability.kind,
          )
        ) {
          void queryClient.invalidateQueries({
            queryKey: queryKeys.energyOverview,
          });
        }
      } else {
        if (
          e.type === "alert_created" &&
          "message" in e &&
          typeof e.message === "string"
        ) {
          setNotice(e.message);
          window.setTimeout(() => setNotice(""), 4500);
        }
        void queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
        if (e.type === "device_availability_changed" && "device_id" in e)
          void queryClient.invalidateQueries({
            queryKey: queryKeys.deviceDetail(e.device_id),
          });
        if (e.type === "alert_created")
          void queryClient.invalidateQueries({ queryKey: queryKeys.notifications });
        if (
          e.type === "alert_created" ||
          e.type === "automation_triggered" ||
          e.type === "scene_activated" ||
          e.type === "activity_created"
        )
          void queryClient.invalidateQueries({ queryKey: queryKeys.activity });
        if (e.type === "context_changed")
          void queryClient.invalidateQueries({
            queryKey: queryKeys.householdContext,
          });
        if (e.type === "automation_run_changed")
          void queryClient.invalidateQueries({
            queryKey: queryKeys.automationRuns(e.automation_id),
          });
        if (e.type === "calendar_changed")
          void queryClient.invalidateQueries({ queryKey: queryKeys.calendar });
        if (e.type === "todos_changed")
          void queryClient.invalidateQueries({ queryKey: queryKeys.todos });
        if (e.type === "network_changed") {
          void queryClient.invalidateQueries({ queryKey: queryKeys.networkOverview });
          void queryClient.invalidateQueries({ queryKey: queryKeys.upnpGateways });
          void queryClient.invalidateQueries({ queryKey: queryKeys.energyOverview });
        }
        if (e.type === "cameras_changed")
          void queryClient.invalidateQueries({ queryKey: queryKeys.cameras });
        if (e.type === "camera_event_created")
          void queryClient.invalidateQueries({ queryKey: queryKeys.cameraEventsRoot });
        if (e.type === "media_changed") {
          void queryClient.invalidateQueries({ queryKey: queryKeys.media });
          void queryClient.invalidateQueries({ queryKey: queryKeys.mediaLibrary });
          void queryClient.invalidateQueries({ queryKey: queryKeys.sonosOverview });
          void queryClient.invalidateQueries({ queryKey: queryKeys.sonosFavorites });
          void queryClient.invalidateQueries({ queryKey: queryKeys.sonosGroupsRoot });
        }
        if (e.type === "weather_changed")
          void queryClient.invalidateQueries({ queryKey: queryKeys.weatherRoot });
        if (e.type === "sun_changed")
          void queryClient.invalidateQueries({ queryKey: queryKeys.sun });
        if (e.type === "zigbee_changed") {
          void queryClient.invalidateQueries({ queryKey: queryKeys.zigbeeCommissioning });
          void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
          void queryClient.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
          void queryClient.invalidateQueries({ queryKey: queryKeys.zigbeeOtaRoot });
        } else if (e.type === "matter_changed") {
          void queryClient.invalidateQueries({ queryKey: queryKeys.matterCommissioning });
          void queryClient.invalidateQueries({ queryKey: queryKeys.matterDiscovery });
          void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
          void queryClient.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
        } else if (e.type === "thread_changed") {
          void queryClient.invalidateQueries({ queryKey: queryKeys.threadNetwork });
          void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
        } else if (e.type === "apple_tv_changed") {
          void queryClient.invalidateQueries({ queryKey: queryKeys.appleTvController });
          void queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers });
          void queryClient.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
        } else if (e.type === "native_discovery_changed") {
          void queryClient.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
          void queryClient.invalidateQueries({ queryKey: queryKeys.psnOverview });
        }
      }
    };
    const connect = () => {
      ws = new WebSocket(
        `${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/api/realtime`,
      );
      ws.onopen = () => {
        setConnected(true);
        void queryClient.invalidateQueries({ queryKey: queryKeys.homeShell });
        void queryClient.invalidateQueries({ queryKey: queryKeys.networkOverview });
        void queryClient.invalidateQueries({ queryKey: queryKeys.upnpGateways });
        void queryClient.invalidateQueries({ queryKey: queryKeys.threadNetwork });
        void queryClient.invalidateQueries({ queryKey: queryKeys.appleTvController });
        void queryClient.invalidateQueries({ queryKey: queryKeys.psnOverview });
      };
      ws.onmessage = handleMessage;
      ws.onclose = () => {
        setConnected(false);
        if (!disposed) reconnectTimer = window.setTimeout(connect, 2_000);
      };
    };
    connect();
    return () => {
      disposed = true;
      if (reconnectTimer !== undefined) window.clearTimeout(reconnectTimer);
      ws?.close();
    };
  }, [enabled, queryClient]);
  return {
    data,
    error: isError ? "Haven is reconnecting to your home…" : "",
    connected,
    notice,
    load,
  };
}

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
    const ws = new WebSocket(
      `${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/api/realtime`,
    );
    ws.onopen = () => setConnected(true);
    ws.onclose = () => setConnected(false);
    ws.onmessage = (m) => {
      const e = JSON.parse(m.data) as RealtimeEvent;
      if (e.type === "state_changed" && "event" in e) {
        const event = e.event;
        const current = queryClient.getQueryData<AppData>(queryKeys.homeShell);
        const changedCapability = current?.home.rooms
          .flatMap((room) => room.devices)
          .flatMap((device) => device.capabilities)
          .find((capability) => capability.id === event.capability_id);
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
        if (e.type === "calendar_changed")
          void queryClient.invalidateQueries({ queryKey: queryKeys.calendar });
        if (e.type === "todos_changed")
          void queryClient.invalidateQueries({ queryKey: queryKeys.todos });
      }
    };
    return () => ws.close();
  }, [enabled, queryClient]);
  return {
    data,
    error: isError ? "Haven is reconnecting to your home…" : "",
    connected,
    notice,
    load,
  };
}

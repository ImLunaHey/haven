import { useCallback, useEffect, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { AppData } from "../appTypes";
import type { RealtimeEvent } from "../types";
export default function useAppData() {
  const queryClient = useQueryClient();
  const { data, isError, refetch } = useQuery({
    queryKey: ["home-shell"],
    queryFn: async (): Promise<AppData> => {
      const [home, scenes, automations] = await Promise.all([
        api.home(),
        api.scenes(),
        api.automations(),
      ]);
      return { home, scenes, automations };
    },
    staleTime: 30_000,
    retry: 3,
  });
  const [connected, setConnected] = useState(false);
  const [notice, setNotice] = useState("");
  const load = useCallback(async () => {
    await refetch();
  }, [refetch]);
  useEffect(() => {
    const ws = new WebSocket(
      `${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/api/realtime`,
    );
    ws.onopen = () => setConnected(true);
    ws.onclose = () => setConnected(false);
    ws.onmessage = (m) => {
      const e = JSON.parse(m.data) as RealtimeEvent;
      if (e.type === "state_changed" && "event" in e) {
        const event = e.event;
        queryClient.setQueryData<AppData>(["home-shell"], (old) =>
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
      } else {
        if (
          e.type === "alert_created" &&
          "message" in e &&
          typeof e.message === "string"
        ) {
          setNotice(e.message);
          window.setTimeout(() => setNotice(""), 4500);
        }
        void queryClient.invalidateQueries({ queryKey: ["home-shell"] });
        if (e.type === "alert_created")
          void queryClient.invalidateQueries({ queryKey: ["notifications"] });
        if (
          e.type === "alert_created" ||
          e.type === "automation_triggered" ||
          e.type === "scene_activated" ||
          e.type === "activity_created"
        )
          void queryClient.invalidateQueries({ queryKey: ["activity"] });
        if (e.type === "context_changed")
          void queryClient.invalidateQueries({
            queryKey: ["household-context"],
          });
      }
    };
    return () => ws.close();
  }, [queryClient]);
  return {
    data,
    error: isError ? "Haven is reconnecting to your home…" : "",
    connected,
    notice,
    load,
  };
}

import { useCallback, useEffect, useEffectEvent, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { queryKeys } from "../queries/queryKeys";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import type { RealtimeEvent } from "../types";
import { applyRealtimeEvent, invalidateQuery } from "../realtimeCache";

export default function useAppData(enabled = true) {
  const queryClient = useQueryClient();
  const { data, isError, refetch } = useHomeShellQuery(enabled);
  const [connected, setConnected] = useState(false);
  const [notice, setNotice] = useState("");
  const load = useCallback(async () => {
    await refetch();
  }, [refetch]);
  const handleMessage = useEffectEvent((message: MessageEvent) => {
    applyRealtimeEvent(
      queryClient,
      JSON.parse(String(message.data)) as RealtimeEvent,
      setNotice,
    );
  });

  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(() => setNotice(""), 4_500);
    return () => window.clearTimeout(timer);
  }, [notice]);

  // react-doctor-disable-next-line react-doctor/effect-needs-cleanup -- reconnecting socket and timer are both released by the returned cleanup
  useEffect(() => {
    if (!enabled) {
      setConnected(false);
      return;
    }

    let disposed = false;
    let reconnectTimer: number | undefined;
    let socket: WebSocket | undefined;

    const connect = () => {
      const nextSocket = new WebSocket(
        `${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/api/realtime`,
      );
      socket = nextSocket;
      nextSocket.onopen = () => {
        setConnected(true);
        invalidateQuery(queryClient, queryKeys.homeShell);
        invalidateQuery(queryClient, queryKeys.networkOverview);
        invalidateQuery(queryClient, queryKeys.upnpGateways);
        invalidateQuery(queryClient, queryKeys.threadNetwork);
        invalidateQuery(queryClient, queryKeys.appleTvController);
        invalidateQuery(queryClient, queryKeys.psnOverview);
      };
      nextSocket.onmessage = handleMessage;
      nextSocket.onclose = () => {
        setConnected(false);
        if (!disposed) reconnectTimer = window.setTimeout(connect, 2_000);
      };
    };

    connect();
    return () => {
      disposed = true;
      if (reconnectTimer !== undefined) window.clearTimeout(reconnectTimer);
      if (socket) {
        socket.onclose = null;
        socket.close();
      }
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

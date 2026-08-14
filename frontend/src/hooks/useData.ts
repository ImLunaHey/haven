import { useCallback, useEffect, useEffectEvent, useState } from "react";
import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import type { AppData } from "../appTypes";
import { queryKeys } from "../queries/queryKeys";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import type { RealtimeEvent } from "../types";

const ENERGY_CAPABILITY_KINDS = new Set([
  "power",
  "energy",
  "battery",
  "energy_storage",
]);

function capabilityKind(data: AppData, capabilityId: string) {
  for (const room of data.home.rooms) {
    for (const device of room.devices) {
      const capability = device.capabilities.find(({ id }) => id === capabilityId);
      if (capability) return capability.kind;
    }
  }
  for (const device of data.home.services) {
    const capability = device.capabilities.find(({ id }) => id === capabilityId);
    if (capability) return capability.kind;
  }
  return undefined;
}

function invalidate(client: QueryClient, queryKey: readonly unknown[]) {
  void client.invalidateQueries({ queryKey });
}

function applyRealtimeEvent(
  client: QueryClient,
  event: RealtimeEvent,
  showNotice: (message: string) => void,
) {
  if (event.type === "state_changed" && "event" in event) {
    const change = event.event;
    const current = client.getQueryData<AppData>(queryKeys.homeShell);
    const changedCapabilityKind = current
      ? capabilityKind(current, change.capability_id)
      : undefined;

    client.setQueryData<AppData>(queryKeys.homeShell, (old) =>
      old
        ? {
            ...old,
            home: {
              ...old.home,
              rooms: old.home.rooms.map((room) => ({
                ...room,
                devices: room.devices.map((device) =>
                  device.id === change.device_id
                    ? {
                        ...device,
                        capabilities: device.capabilities.map((capability) =>
                          capability.id === change.capability_id
                            ? { ...capability, value: change.value }
                            : capability,
                        ),
                      }
                    : device,
                ),
              })),
              services: old.home.services.map((device) =>
                device.id === change.device_id
                  ? {
                      ...device,
                      capabilities: device.capabilities.map((capability) =>
                        capability.id === change.capability_id
                          ? { ...capability, value: change.value }
                          : capability,
                      ),
                    }
                  : device,
              ),
            },
          }
        : old,
    );

    invalidate(client, queryKeys.deviceDetail(change.device_id));
    if (
      changedCapabilityKind &&
      ENERGY_CAPABILITY_KINDS.has(changedCapabilityKind)
    ) {
      invalidate(client, queryKeys.energyOverview);
    }
    return;
  }

  if (
    event.type === "alert_created" &&
    "message" in event &&
    typeof event.message === "string"
  ) {
    showNotice(event.message);
  }

  invalidate(client, queryKeys.homeShell);
  if (event.type === "device_availability_changed" && "device_id" in event) {
    invalidate(client, queryKeys.deviceDetail(event.device_id));
  }
  if (event.type === "alert_created") {
    invalidate(client, queryKeys.notifications);
  }
  if (
    event.type === "alert_created" ||
    event.type === "automation_triggered" ||
    event.type === "scene_activated" ||
    event.type === "activity_created"
  ) {
    invalidate(client, queryKeys.activity);
  }
  if (event.type === "context_changed") {
    invalidate(client, queryKeys.householdContext);
  }
  if (event.type === "automation_run_changed") {
    invalidate(client, queryKeys.automationRuns(event.automation_id));
  }
  if (event.type === "calendar_changed") {
    invalidate(client, queryKeys.calendar);
  }
  if (event.type === "todos_changed") {
    invalidate(client, queryKeys.todos);
  }
  if (event.type === "network_changed") {
    invalidate(client, queryKeys.networkOverview);
    invalidate(client, queryKeys.upnpGateways);
    invalidate(client, queryKeys.energyOverview);
  }
  if (event.type === "cameras_changed") {
    invalidate(client, queryKeys.cameras);
  }
  if (event.type === "camera_event_created") {
    invalidate(client, queryKeys.cameraEventsRoot);
  }
  if (event.type === "media_changed") {
    invalidate(client, queryKeys.media);
    invalidate(client, queryKeys.mediaLibrary);
    invalidate(client, queryKeys.sonosOverview);
    invalidate(client, queryKeys.sonosFavorites);
    invalidate(client, queryKeys.sonosGroupsRoot);
  }
  if (event.type === "weather_changed") {
    invalidate(client, queryKeys.weatherRoot);
  }
  if (event.type === "sun_changed") {
    invalidate(client, queryKeys.sun);
  }
  if (event.type === "zigbee_changed") {
    invalidate(client, queryKeys.zigbeeCommissioning);
    invalidate(client, queryKeys.integrationControllers);
    invalidate(client, queryKeys.nativeDiscovery);
    invalidate(client, queryKeys.zigbeeOtaRoot);
  } else if (event.type === "matter_changed") {
    invalidate(client, queryKeys.matterCommissioning);
    invalidate(client, queryKeys.matterDiscovery);
    invalidate(client, queryKeys.integrationControllers);
    invalidate(client, queryKeys.nativeDiscovery);
  } else if (event.type === "thread_changed") {
    invalidate(client, queryKeys.threadNetwork);
    invalidate(client, queryKeys.integrationControllers);
  } else if (event.type === "apple_tv_changed") {
    invalidate(client, queryKeys.appleTvController);
    invalidate(client, queryKeys.integrationControllers);
    invalidate(client, queryKeys.nativeDiscovery);
  } else if (event.type === "native_discovery_changed") {
    invalidate(client, queryKeys.nativeDiscovery);
    invalidate(client, queryKeys.psnOverview);
  }
}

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
        invalidate(queryClient, queryKeys.homeShell);
        invalidate(queryClient, queryKeys.networkOverview);
        invalidate(queryClient, queryKeys.upnpGateways);
        invalidate(queryClient, queryKeys.threadNetwork);
        invalidate(queryClient, queryKeys.appleTvController);
        invalidate(queryClient, queryKeys.psnOverview);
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

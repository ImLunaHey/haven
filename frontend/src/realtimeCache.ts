import type { QueryClient } from "@tanstack/react-query";
import type { AppData } from "./appTypes";
import { queryKeys } from "./queries/queryKeys";
import type { RealtimeEvent } from "./types";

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

export function invalidateQuery(client: QueryClient, queryKey: readonly unknown[]) {
  void client.invalidateQueries({ queryKey });
}

export function applyRealtimeEvent(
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

    invalidateQuery(client, queryKeys.deviceDetail(change.device_id));
    if (
      changedCapabilityKind &&
      ENERGY_CAPABILITY_KINDS.has(changedCapabilityKind)
    ) {
      invalidateQuery(client, queryKeys.energyOverview);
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

  invalidateQuery(client, queryKeys.homeShell);
  if (event.type === "device_availability_changed" && "device_id" in event) {
    invalidateQuery(client, queryKeys.deviceDetail(event.device_id));
  }
  if (event.type === "alert_created") {
    invalidateQuery(client, queryKeys.notifications);
  }
  if (
    event.type === "alert_created" ||
    event.type === "automation_triggered" ||
    event.type === "scene_activated" ||
    event.type === "activity_created"
  ) {
    invalidateQuery(client, queryKeys.activity);
  }
  if (event.type === "context_changed") {
    invalidateQuery(client, queryKeys.householdContext);
  }
  if (event.type === "automation_run_changed") {
    invalidateQuery(client, queryKeys.automationRuns(event.automation_id));
  }
  if (event.type === "calendar_changed") {
    invalidateQuery(client, queryKeys.calendar);
  }
  if (event.type === "todos_changed") {
    invalidateQuery(client, queryKeys.todos);
  }
  if (event.type === "network_changed") {
    invalidateQuery(client, queryKeys.networkOverview);
    invalidateQuery(client, queryKeys.upnpGateways);
    invalidateQuery(client, queryKeys.energyOverview);
  }
  if (event.type === "cameras_changed") {
    invalidateQuery(client, queryKeys.cameras);
  }
  if (event.type === "camera_event_created") {
    invalidateQuery(client, queryKeys.cameraEventsRoot);
  }
  if (event.type === "media_changed") {
    invalidateQuery(client, queryKeys.media);
    invalidateQuery(client, queryKeys.mediaLibrary);
    invalidateQuery(client, queryKeys.sonosOverview);
    invalidateQuery(client, queryKeys.sonosFavorites);
    invalidateQuery(client, queryKeys.sonosGroupsRoot);
  }
  if (event.type === "weather_changed") {
    invalidateQuery(client, queryKeys.weatherRoot);
  }
  if (event.type === "sun_changed") {
    invalidateQuery(client, queryKeys.sun);
  }
  if (event.type === "zigbee_changed") {
    invalidateQuery(client, queryKeys.zigbeeCommissioning);
    invalidateQuery(client, queryKeys.integrationControllers);
    invalidateQuery(client, queryKeys.nativeDiscovery);
    invalidateQuery(client, queryKeys.zigbeeOtaRoot);
  } else if (event.type === "matter_changed") {
    invalidateQuery(client, queryKeys.matterCommissioning);
    invalidateQuery(client, queryKeys.matterDiscovery);
    invalidateQuery(client, queryKeys.integrationControllers);
    invalidateQuery(client, queryKeys.nativeDiscovery);
  } else if (event.type === "thread_changed") {
    invalidateQuery(client, queryKeys.threadNetwork);
    invalidateQuery(client, queryKeys.integrationControllers);
  } else if (event.type === "apple_tv_changed") {
    invalidateQuery(client, queryKeys.appleTvController);
    invalidateQuery(client, queryKeys.integrationControllers);
    invalidateQuery(client, queryKeys.nativeDiscovery);
  } else if (event.type === "native_discovery_changed") {
    invalidateQuery(client, queryKeys.nativeDiscovery);
    invalidateQuery(client, queryKeys.psnOverview);
  }
}

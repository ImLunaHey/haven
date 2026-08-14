import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { Value } from "../types";
import { queryKeys } from "./queryKeys";

export function useDeviceCommand(protectedOverride = false) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({
      deviceId,
      capabilityId,
      value,
    }: {
      deviceId: string;
      capabilityId: string;
      value: Value;
    }) => protectedOverride
      ? api.protectedCommand(deviceId, capabilityId, value)
      : api.command(deviceId, capabilityId, value),
    onSuccess: (_data, { deviceId }) => {
      void client.invalidateQueries({ queryKey: queryKeys.homeShell });
      void client.invalidateQueries({ queryKey: queryKeys.deviceDetail(deviceId) });
    },
  });
}

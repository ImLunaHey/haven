import { useMutation } from "@tanstack/react-query";
import { api } from "../api";
import type { Value } from "../types";

export function useDeviceCommand(protectedOverride = false) {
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
  });
}

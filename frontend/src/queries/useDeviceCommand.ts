import { useMutation } from "@tanstack/react-query";
import { api } from "../api";
import type { Value } from "../types";

export function useDeviceCommand() {
  return useMutation({
    mutationFn: ({
      deviceId,
      capabilityId,
      value,
    }: {
      deviceId: string;
      capabilityId: string;
      value: Value;
    }) => api.command(deviceId, capabilityId, value),
  });
}

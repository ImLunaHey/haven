import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useZigbeeOtaStatusQuery(deviceId: string, enabled = true) {
  return useQuery({
    queryKey: queryKeys.zigbeeOta(deviceId),
    queryFn: () => api.zigbeeOtaStatus(deviceId),
    enabled,
    staleTime: 30_000,
  });
}

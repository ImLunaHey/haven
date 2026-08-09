import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useDeviceDetailQuery(deviceId?: string) {
  return useQuery({
    queryKey: queryKeys.deviceDetail(deviceId),
    queryFn: () => api.deviceDetail(deviceId!),
    enabled: Boolean(deviceId),
    staleTime: 3_000,
    refetchInterval: 15_000,
  });
}

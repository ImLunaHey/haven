import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useTpLinkDeviceDiscoveryQuery(enabled: boolean) {
  return useQuery({
    queryKey: queryKeys.tpLinkDeviceDiscovery,
    queryFn: api.discoverTpLinkDevices,
    enabled,
    staleTime: 30_000,
    refetchInterval: enabled ? 60_000 : false,
  });
}

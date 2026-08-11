import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useShellyDeviceDiscoveryQuery() {
  return useQuery({
    queryKey: queryKeys.shellyDeviceDiscovery,
    queryFn: api.discoverShellyDevices,
    staleTime: 30_000,
    refetchInterval: 60_000,
  });
}

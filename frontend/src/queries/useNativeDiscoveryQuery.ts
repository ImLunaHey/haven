import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useNativeDiscoveryQuery() {
  return useQuery({
    queryKey: queryKeys.nativeDiscovery,
    queryFn: api.discoveredDevices,
    refetchInterval: 5_000,
  });
}

import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useMatterDiscoveryQuery(enabled: boolean) {
  return useQuery({
    queryKey: queryKeys.matterDiscovery,
    queryFn: api.discoverMatterDevices,
    enabled,
    staleTime: 15_000,
    refetchInterval: enabled ? 30_000 : false,
  });
}

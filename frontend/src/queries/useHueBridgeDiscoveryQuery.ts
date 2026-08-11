import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useHueBridgeDiscoveryQuery() {
  return useQuery({
    queryKey: queryKeys.hueBridgeDiscovery,
    queryFn: api.discoverHueBridges,
    staleTime: 30_000,
    refetchInterval: 60_000,
  });
}

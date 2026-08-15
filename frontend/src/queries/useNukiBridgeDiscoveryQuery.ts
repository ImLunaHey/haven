import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useNukiBridgeDiscoveryQuery() {
  return useQuery({
    queryKey: queryKeys.nukiBridgeDiscovery,
    queryFn: () => api.discoverNukiBridges(),
    enabled: false,
  });
}

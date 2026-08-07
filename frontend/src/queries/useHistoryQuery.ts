import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useHistoryQuery(capabilityId?: string, range = "24h") {
  return useQuery({
    queryKey: queryKeys.history(capabilityId, range),
    queryFn: () => api.history(capabilityId!, range),
    enabled: Boolean(capabilityId),
    staleTime: 3_000,
    refetchInterval: 8_000,
  });
}

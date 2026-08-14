import { useSuspenseQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

function historyQuery(capabilityId: string, range: string) {
  return {
    queryKey: queryKeys.history(capabilityId, range),
    queryFn: () => api.history(capabilityId, range),
    staleTime: 3_000,
    refetchInterval: 8_000,
  };
}

export function useSuspenseHistoryQuery(capabilityId: string, range = "24h") {
  return useSuspenseQuery(historyQuery(capabilityId, range));
}

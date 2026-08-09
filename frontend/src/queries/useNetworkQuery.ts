import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useNetworkQuery() {
  return useQuery({
    queryKey: queryKeys.networkOverview,
    queryFn: api.network,
    staleTime: 5_000,
    refetchInterval: 15_000,
  });
}

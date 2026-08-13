import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function usePsnOverviewQuery() {
  return useQuery({
    queryKey: queryKeys.psnOverview,
    queryFn: api.psnOverview,
    staleTime: 30_000,
    refetchInterval: 60_000,
  });
}

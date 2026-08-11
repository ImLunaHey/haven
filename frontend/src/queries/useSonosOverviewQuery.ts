import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useSonosOverviewQuery() {
  return useQuery({
    queryKey: queryKeys.sonosOverview,
    queryFn: api.sonos,
    staleTime: 10_000,
  });
}

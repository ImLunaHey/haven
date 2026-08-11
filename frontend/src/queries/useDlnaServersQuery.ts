import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useDlnaServersQuery() {
  return useQuery({ queryKey: queryKeys.dlnaServers, queryFn: api.dlnaServers, staleTime: 60_000 });
}

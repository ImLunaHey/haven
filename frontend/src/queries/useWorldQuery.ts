import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useWorldQuery() {
  return useQuery({
    queryKey: queryKeys.world,
    queryFn: api.world,
    staleTime: 15_000,
    refetchInterval: 30_000,
  });
}

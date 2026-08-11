import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useSunQuery() {
  return useQuery({
    queryKey: queryKeys.sun,
    queryFn: api.sun,
    staleTime: 30_000,
  });
}

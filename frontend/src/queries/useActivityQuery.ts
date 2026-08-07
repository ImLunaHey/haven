import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useActivityQuery() {
  return useQuery({
    queryKey: queryKeys.activity,
    queryFn: api.activity,
    refetchInterval: 15_000,
  });
}

import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useSchedulesQuery() {
  return useQuery({
    queryKey: queryKeys.schedules,
    queryFn: api.schedules,
    refetchInterval: 15_000,
  });
}

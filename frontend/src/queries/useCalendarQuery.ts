import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
export function useCalendarQuery() {
  return useQuery({ queryKey: queryKeys.calendar, queryFn: api.calendar });
}

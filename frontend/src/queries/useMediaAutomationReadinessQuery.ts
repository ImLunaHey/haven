import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useMediaAutomationReadinessQuery() {
  return useQuery({
    queryKey: queryKeys.mediaAutomationReadiness,
    queryFn: api.mediaAutomationReadiness,
    staleTime: 30_000,
  });
}

import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useAutomationRunsQuery(automationId?: string) {
  return useQuery({
    queryKey: queryKeys.automationRuns(automationId ?? "none"),
    queryFn: () => api.runs(automationId ?? ""),
    enabled: Boolean(automationId),
  });
}

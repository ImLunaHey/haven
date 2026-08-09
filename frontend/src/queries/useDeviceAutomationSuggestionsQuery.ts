import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useDeviceAutomationSuggestionsQuery(deviceId?: string) {
  return useQuery({
    queryKey: queryKeys.deviceAutomationSuggestions(deviceId),
    queryFn: () => api.deviceAutomationSuggestions(deviceId!),
    enabled: Boolean(deviceId),
    staleTime: 30_000,
  });
}

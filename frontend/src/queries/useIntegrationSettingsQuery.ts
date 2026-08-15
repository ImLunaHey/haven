import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useIntegrationSettingsQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.integrationSettings,
    queryFn: api.integrationSettings,
    enabled,
    staleTime: 30_000,
  });
}

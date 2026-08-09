import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useIntegrationSettingsQuery() {
  return useQuery({
    queryKey: queryKeys.integrationSettings,
    queryFn: api.integrationSettings,
    staleTime: 30_000,
  });
}

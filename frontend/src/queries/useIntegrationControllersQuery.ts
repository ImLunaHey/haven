import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useIntegrationControllersQuery() {
  return useQuery({
    queryKey: queryKeys.integrationControllers,
    queryFn: api.integrationControllers,
    staleTime: 30_000,
  });
}

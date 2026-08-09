import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useAutomationPacksQuery() {
  return useQuery({ queryKey: queryKeys.automationPacks, queryFn: api.automationPacks });
}

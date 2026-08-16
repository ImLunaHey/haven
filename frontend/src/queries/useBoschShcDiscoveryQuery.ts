import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useBoschShcDiscoveryQuery() {
  return useQuery({
    queryKey: queryKeys.boschShcDiscovery,
    queryFn: api.discoverBoschShcControllers,
    enabled: false,
    staleTime: 30_000,
  });
}

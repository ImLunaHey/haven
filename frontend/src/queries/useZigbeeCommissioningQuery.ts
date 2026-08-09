import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useZigbeeCommissioningQuery() {
  return useQuery({
    queryKey: queryKeys.zigbeeCommissioning,
    queryFn: api.zigbeeCommissioning,
    staleTime: 30_000,
  });
}

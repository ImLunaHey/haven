import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useThreadNetworkQuery() {
  return useQuery({
    queryKey: queryKeys.threadNetwork,
    queryFn: api.threadNetwork,
    staleTime: 30_000,
  });
}

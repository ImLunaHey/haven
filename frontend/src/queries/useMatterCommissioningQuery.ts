import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useMatterCommissioningQuery() {
  return useQuery({
    queryKey: queryKeys.matterCommissioning,
    queryFn: api.matterCommissioning,
    refetchInterval: (query) =>
      query.state.data?.state === "starting" || query.state.data?.state === "commissioning"
        ? 1_000
        : false,
  });
}

import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useZWaveControllerQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.zWaveController,
    queryFn: api.zWaveController,
    enabled,
    refetchInterval: (query) =>
      ["including", "excluding", "healing", "starting"].includes(query.state.data?.state ?? "")
        ? 1_000
        : 10_000,
  });
}

import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useCamerasQuery() {
  return useQuery({
    queryKey: queryKeys.cameras,
    queryFn: api.cameras,
    staleTime: 5_000,
    refetchInterval: 15_000,
  });
}

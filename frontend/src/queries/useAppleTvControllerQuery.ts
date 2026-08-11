import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useAppleTvControllerQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.appleTvController,
    queryFn: api.appleTvController,
    enabled,
  });
}

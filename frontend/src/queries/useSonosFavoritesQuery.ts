import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useSonosFavoritesQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.sonosFavorites,
    queryFn: api.sonosFavorites,
    enabled,
    staleTime: 30_000,
  });
}

import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useRadioFacetsQuery() {
  return useQuery({
    queryKey: queryKeys.radioFacets,
    queryFn: api.radioFacets,
    staleTime: 60 * 60_000,
  });
}

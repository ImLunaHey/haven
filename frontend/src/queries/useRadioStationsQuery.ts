import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import type { RadioStationFilter } from "../types";
import { queryKeys } from "./queryKeys";

export function useRadioStationsQuery(filter: RadioStationFilter) {
  return useQuery({
    queryKey: queryKeys.radioStations(filter),
    queryFn: () => api.radioStations(filter),
    staleTime: 5 * 60_000,
  });
}

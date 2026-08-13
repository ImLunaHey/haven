import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useEnergyMeterTopologyQuery() {
  return useQuery({
    queryKey: queryKeys.energyMeterTopology,
    queryFn: api.energyMeterTopology,
    refetchInterval: 30_000,
  });
}

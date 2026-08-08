import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";
export function useWeatherQuery(hours = 48) {
  return useQuery({ queryKey: queryKeys.weather(hours), queryFn: () => api.weather(hours) });
}

import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useHouseholdContextQuery() {
  return useQuery({
    queryKey: queryKeys.householdContext,
    queryFn: api.context,
  });
}

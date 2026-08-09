import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useHomeKitControllerQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.homeKitController,
    queryFn: api.homeKitController,
    enabled,
  });
}

import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useDiscoverHomeKit() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: api.discoverHomeKit,
    onSuccess: (status) => client.setQueryData(queryKeys.homeKitController, status),
  });
}

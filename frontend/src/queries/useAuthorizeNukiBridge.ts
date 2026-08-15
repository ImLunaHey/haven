import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useAuthorizeNukiBridge() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: Parameters<typeof api.authorizeNukiBridge>[0]) => api.authorizeNukiBridge(input),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.nukiBridgeDiscovery });
    },
  });
}

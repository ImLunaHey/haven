import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { DeleteUpnpPortMappingInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useDeleteUpnpPortMapping() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ gatewayId, input }: { gatewayId: string; input: DeleteUpnpPortMappingInput }) =>
      api.deleteUpnpPortMapping(gatewayId, input),
    onSuccess: (overview) => {
      client.setQueryData(queryKeys.upnpGateways, overview);
      void client.invalidateQueries({ queryKey: queryKeys.activity });
    },
  });
}

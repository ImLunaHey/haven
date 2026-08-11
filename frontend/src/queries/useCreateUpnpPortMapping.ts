import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpnpPortMappingInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useCreateUpnpPortMapping() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ gatewayId, input }: { gatewayId: string; input: UpnpPortMappingInput }) =>
      api.createUpnpPortMapping(gatewayId, input),
    onSuccess: (overview) => {
      client.setQueryData(queryKeys.upnpGateways, overview);
      void client.invalidateQueries({ queryKey: queryKeys.activity });
    },
  });
}

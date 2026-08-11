import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useUpnpGatewaysQuery() {
  return useQuery({
    queryKey: queryKeys.upnpGateways,
    queryFn: api.upnpGateways,
    staleTime: 10_000,
  });
}

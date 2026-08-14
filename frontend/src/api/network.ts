import type {
  DeleteUpnpPortMappingInput,
  NetworkOverview,
  UpnpGatewayOverview,
  UpnpPortMappingInput,
} from "../types";
import { request } from "./request";

export const networkApi = {
  network: () => request<NetworkOverview>("/api/network"),
  upnpGateways: () =>
    request<UpnpGatewayOverview>("/api/network/upnp-gateways"),
  createUpnpPortMapping: (gatewayId: string, input: UpnpPortMappingInput) =>
    request<UpnpGatewayOverview>(
      `/api/network/upnp-gateways/${encodeURIComponent(gatewayId)}/port-mappings`,
      {
        method: "POST",
        body: JSON.stringify(input),
      },
    ),
  deleteUpnpPortMapping: (
    gatewayId: string,
    input: DeleteUpnpPortMappingInput,
  ) =>
    request<UpnpGatewayOverview>(
      `/api/network/upnp-gateways/${encodeURIComponent(gatewayId)}/port-mappings`,
      {
        method: "DELETE",
        body: JSON.stringify(input),
      },
    ),
};

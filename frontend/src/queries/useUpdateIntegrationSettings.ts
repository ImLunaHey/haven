import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpdateIntegrationSettingsInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateIntegrationSettings() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: UpdateIntegrationSettingsInput) =>
      api.updateIntegrationSettings(input),
    onSuccess: (settings) => {
      client.setQueryData(queryKeys.integrationSettings, settings);
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      void client.invalidateQueries({ queryKey: queryKeys.appleTvController });
      void client.invalidateQueries({ queryKey: queryKeys.health });
      void client.invalidateQueries({ queryKey: queryKeys.matterCommissioning });
      void client.invalidateQueries({ queryKey: queryKeys.matterDiscovery });
      void client.invalidateQueries({ queryKey: queryKeys.threadNetwork });
      void client.invalidateQueries({ queryKey: queryKeys.zigbeeCommissioning });
      void client.invalidateQueries({ queryKey: queryKeys.zWaveController });
      void client.invalidateQueries({ queryKey: queryKeys.nativeDiscovery });
      void client.invalidateQueries({ queryKey: queryKeys.cameras });
      void client.invalidateQueries({ queryKey: queryKeys.sonosOverview });
      void client.invalidateQueries({ queryKey: queryKeys.sonosFavorites });
      void client.invalidateQueries({ queryKey: queryKeys.upnpGateways });
    },
  });
}

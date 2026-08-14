import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function usePlayRadioStation() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({
      stationId,
      deviceId,
      sourceCapabilityId,
      playbackCapabilityId,
    }: {
      stationId: string;
      deviceId: string;
      sourceCapabilityId: string;
      playbackCapabilityId: string;
    }) => {
      const playback = await api.radioPlayback(stationId);
      await api.command(deviceId, sourceCapabilityId, playback.url);
      await api.command(deviceId, playbackCapabilityId, "play");
      return playback;
    },
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.homeShell });
      void client.invalidateQueries({ queryKey: queryKeys.media });
    },
  });
}

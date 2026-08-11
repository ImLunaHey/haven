import { useMutation } from "@tanstack/react-query";
import { api } from "../api";

export function usePlayRadioStation() {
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
  });
}

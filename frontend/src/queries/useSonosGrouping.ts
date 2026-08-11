import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SonosGroupingInput } from "../types";
import { invalidateSonos } from "./invalidateSonos";

export function useSonosGrouping() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ playerId, input }: { playerId: string; input: SonosGroupingInput }) =>
      api.groupSonosPlayer(playerId, input),
    onSuccess: () => invalidateSonos(client),
  });
}

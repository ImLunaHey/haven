import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { invalidateSonos } from "./invalidateSonos";

export function usePlaySonosFavorite() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ favoriteId, groupId }: { favoriteId: string; groupId: string }) =>
      api.playSonosFavorite(favoriteId, { group_id: groupId }),
    onSuccess: (_, { groupId }) => invalidateSonos(client, groupId),
  });
}

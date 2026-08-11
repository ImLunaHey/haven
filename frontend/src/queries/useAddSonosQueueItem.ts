import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SonosQueueAddInput } from "../types";
import { invalidateSonos } from "./invalidateSonos";

export function useAddSonosQueueItem() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ groupId, input }: { groupId: string; input: SonosQueueAddInput }) =>
      api.addSonosQueueItem(groupId, input),
    onSuccess: (_, { groupId }) => invalidateSonos(client, groupId),
  });
}

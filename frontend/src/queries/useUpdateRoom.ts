import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { RoomInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateRoom() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, input }: { id: string; input: RoomInput }) => api.updateRoom(id, input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: queryKeys.homeShell }),
  });
}

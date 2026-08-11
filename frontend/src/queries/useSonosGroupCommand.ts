import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { SonosGroupCommandInput } from "../types";
import { invalidateSonos } from "./invalidateSonos";

export function useSonosGroupCommand() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ groupId, command }: { groupId: string; command: SonosGroupCommandInput }) =>
      api.commandSonosGroup(groupId, command),
    onSuccess: (_, { groupId }) => invalidateSonos(client, groupId),
  });
}

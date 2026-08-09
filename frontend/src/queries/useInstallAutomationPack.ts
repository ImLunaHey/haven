import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useInstallAutomationPack() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.installAutomationPack(id),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: queryKeys.automationPacks });
      void client.invalidateQueries({ queryKey: queryKeys.homeShell });
      void client.invalidateQueries({ queryKey: queryKeys.activity });
      void client.invalidateQueries({ queryKey: queryKeys.certifications });
    },
  });
}

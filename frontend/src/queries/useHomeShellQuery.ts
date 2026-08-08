import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import type { AppData } from "../appTypes";
import { queryKeys } from "./queryKeys";

export function useHomeShellQuery(enabled = true) {
  return useQuery({
    queryKey: queryKeys.homeShell,
    queryFn: async (): Promise<AppData> => {
      const [home, scenes, automations] = await Promise.all([
        api.home(),
        api.scenes(),
        api.automations(),
      ]);
      return { home, scenes, automations };
    },
    staleTime: 30_000,
    retry: 3,
    enabled,
  });
}

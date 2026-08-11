import type { QueryClient } from "@tanstack/react-query";
import { queryKeys } from "./queryKeys";

export function invalidateSonos(client: QueryClient, groupId?: string) {
  void client.invalidateQueries({ queryKey: queryKeys.sonosOverview });
  void client.invalidateQueries({ queryKey: queryKeys.sonosFavorites });
  void client.invalidateQueries({ queryKey: queryKeys.homeShell });
  if (groupId) void client.invalidateQueries({ queryKey: queryKeys.sonosQueue(groupId) });
}

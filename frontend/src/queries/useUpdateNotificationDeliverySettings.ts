import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { UpdateNotificationDeliveryInput } from "../types";
import { queryKeys } from "./queryKeys";

export function useUpdateNotificationDeliverySettings() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: UpdateNotificationDeliveryInput) => api.updateNotificationDeliverySettings(input),
    onSuccess: (settings) => {
      client.setQueryData(queryKeys.notificationDelivery, settings);
      void client.invalidateQueries({ queryKey: queryKeys.health });
    },
  });
}

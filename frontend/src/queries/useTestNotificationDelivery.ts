import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { queryKeys } from "./queryKeys";

export function useTestNotificationDelivery() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: api.testNotificationDelivery,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.notifications });
      void queryClient.invalidateQueries({ queryKey: queryKeys.activity });
    },
  });
}

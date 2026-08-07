import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import type { Notification } from "../types";
import { queryKeys } from "./queryKeys";

export function useMarkNotificationRead() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (notification: Notification) =>
      notification.read
        ? Promise.resolve()
        : api.readNotification(notification.id).then(() => undefined),
    onSuccess: (_, notification) => {
      queryClient.setQueryData<Notification[]>(
        queryKeys.notifications,
        (items = []) =>
          items.map((item) =>
            item.id === notification.id ? { ...item, read: true } : item,
          ),
      );
    },
  });
}

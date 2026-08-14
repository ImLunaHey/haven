import { Bell, Check, X } from "lucide-react";
import type { Notification as HomeNotification } from "../types";
import { useMarkNotificationRead } from "../queries/useMarkNotificationRead";
import { useNotificationsQuery } from "../queries/useNotificationsQuery";

export default function NotificationDrawer({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const { data: notifications = [] } = useNotificationsQuery(open);
  const markReadMutation = useMarkNotificationRead();

  if (!open) return null;

  const markRead = async (item: HomeNotification) => {
    await markReadMutation.mutateAsync(item);
  };

  return (
    <>
      <button
        aria-label="Close notifications"
        className="fixed inset-0 z-39 border-0 bg-[#10182736] backdrop-blur-[2px]"
        onClick={onClose}
        type="button"
      />
      <aside
        aria-label="Notifications"
        className="fixed inset-y-0 right-0 z-40 w-[min(420px,100vw)] border-l border-[var(--separator)] bg-[var(--canvas)] p-6 shadow-[-12px_0_32px_#1118271a]"
      >
        <div className="flex items-center justify-between px-0.5 pb-5 pt-1">
          <div>
            <h2 className="m-0 text-2xl">Notifications</h2>
            <p className="mb-0 mt-1 text-xs text-[var(--text-muted)]">
              Recent moments from your home
            </p>
          </div>
          <button
            aria-label="Close notifications"
            className="grid size-9 place-items-center rounded-md border-0 bg-[var(--surface-muted)] text-[var(--text-muted)]"
            onClick={onClose}
            type="button"
          >
            <X className="size-4.5" />
          </button>
        </div>
        <div className="grid gap-2">
          {notifications.length ? (
            notifications.map((item) => (
              <button
                key={item.id}
                className={`relative flex w-full items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3.5 text-left ${item.read ? "opacity-65" : ""}`}
                onClick={() => void markRead(item)}
                type="button"
              >
                <span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]">
                  <Bell className="size-4" />
                </span>
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="flex items-center gap-2">
                    <b className="text-xs">{item.title}</b>
                    <small className="rounded bg-[var(--surface-muted)] px-1.5 py-0.5 text-[8px] capitalize text-[var(--text-muted)]">
                      {item.priority}
                    </small>
                  </span>
                  <span className="mt-1 text-[11px] text-[var(--text-muted)]">
                    {item.message}
                  </span>
                  <small className="mt-1 text-[10px] text-[var(--text-muted)]">
                    {new Date(item.created_at).toLocaleString([], {
                      dateStyle: "medium",
                      timeStyle: "short",
                    })}
                  </small>
                </span>
                {!item.read && (
                  <i className="size-1.5 shrink-0 rounded-full bg-[var(--accent)]" />
                )}
              </button>
            ))
          ) : (
            <div className="grid place-items-center px-5 py-20 text-center text-[var(--text-muted)]">
              <Check className="mb-3 size-9 text-emerald-500" />
              <b>All quiet</b>
              <p className="mt-2 text-xs">There are no notifications yet.</p>
            </div>
          )}
        </div>
      </aside>
    </>
  );
}

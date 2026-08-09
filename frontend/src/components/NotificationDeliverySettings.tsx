import { BellRing, ExternalLink } from "lucide-react";
import { useTestNotificationDelivery } from "../queries/useTestNotificationDelivery";

export default function NotificationDeliverySettings({ status }: { status?: string }) {
  const testDelivery = useTestNotificationDelivery();
  const configured = status === "configured";
  return (
    <section className="panel settings-section">
      <div className="mb-3 flex items-start gap-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">
          <BellRing className="size-4" />
        </span>
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-[13px] font-semibold">Notification delivery</h2>
          <p className="mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">
            Alerts always stay in Haven. brrr can additionally deliver them to your Apple devices.
          </p>
        </div>
        <span className={`rounded-full px-2.5 py-1 text-[9px] ${configured ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
          {configured ? "Connected" : "Not configured"}
        </span>
      </div>
      {configured && (
        <p className="mb-3 mt-0 rounded-lg bg-[var(--surface-muted)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]">
          Routine alerts follow quiet hours. Time-sensitive alerts break through summaries, and safety keywords use critical delivery. Failed sends retry automatically while the alert remains stored in Haven.
        </p>
      )}
      <div className="flex flex-wrap items-center gap-2">
        <button
          className="inline-flex min-h-10 flex-1 items-center justify-center rounded-md bg-[var(--accent)] px-4 text-xs font-semibold text-white disabled:cursor-not-allowed disabled:opacity-50"
          disabled={!configured || testDelivery.isPending}
          onClick={() => testDelivery.mutate()}
          type="button"
        >
          {testDelivery.isPending ? "Sending…" : testDelivery.isSuccess ? "Test sent" : "Send test notification"}
        </button>
        <a
          className="inline-flex min-h-10 items-center justify-center gap-1.5 rounded-md border border-[var(--separator)] px-3 text-[11px] text-[var(--text)] no-underline"
          href="https://brrr.now/docs/"
          rel="noreferrer"
          target="_blank"
        >
          Setup guide <ExternalLink className="size-3.5" />
        </a>
      </div>
      {!configured && (
        <p className="mb-0 mt-2 text-[10px] text-[var(--text-muted)]">
          Add your webhook key under <code>[notifications.brrr]</code> in haven.toml. It hot-reloads.
        </p>
      )}
      {testDelivery.isError && <p role="alert" className="mb-0 mt-2 text-[10px] text-[var(--danger)]">The test could not be delivered. Your internal Haven alert is still safe.</p>}
    </section>
  );
}

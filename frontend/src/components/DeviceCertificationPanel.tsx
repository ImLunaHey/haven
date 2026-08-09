import { AlertTriangle, Check, CircleDashed, FlaskConical, LoaderCircle, ScanLine, ShieldCheck, X } from "lucide-react";
import { useDeviceCertificationQuery } from "../queries/useDeviceCertificationQuery";
import { useRunDeviceCertification } from "../queries/useRunDeviceCertification";
import type { CertificationCheckStatus, DeviceCertification } from "../types";

const checkPresentation: Record<CertificationCheckStatus, { icon: typeof Check; className: string }> = {
  passed: { icon: Check, className: "text-[var(--success)] bg-[var(--success-soft)]" },
  needs_evidence: { icon: CircleDashed, className: "text-[var(--warning)] bg-[color-mix(in_srgb,var(--warning)_10%,transparent)]" },
  blocked: { icon: X, className: "text-[var(--danger)] bg-[var(--danger-soft)]" },
  not_applicable: { icon: Check, className: "text-[var(--text-muted)] bg-[var(--surface-muted)]" },
};

const stateCopy: Record<DeviceCertification["state"], string> = {
  certified: "Certified for this Haven installation",
  needs_evidence: "More live evidence needed",
  blocked: "Acceptance is blocked",
  test_only: "Virtual test fixture",
};

export default function DeviceCertificationPanel({
  deviceId,
  onCompleted,
}: {
  deviceId: string;
  onCompleted?: (certification: DeviceCertification) => void;
}) {
  const certification = useDeviceCertificationQuery(deviceId);
  const run = useRunDeviceCertification();
  const result = run.data ?? certification.data;
  const StateIcon = result?.state === "certified" ? ShieldCheck : result?.state === "test_only" ? FlaskConical : AlertTriangle;

  return (
    <section className="overflow-hidden rounded-xl border border-[var(--separator)]" aria-label="Device acceptance">
      <div className="flex items-start gap-3 border-b border-[var(--separator)] p-4">
        <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${result?.state === "certified" ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}><StateIcon className="size-4" /></span>
        <div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold">Acceptance certification</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Read-only checks use evidence already produced by the real state, history, command, and automation paths.</p></div>
        {result && <span className="shrink-0 rounded-full bg-[var(--surface-muted)] px-2.5 py-1 text-[8px] font-semibold text-[var(--text-muted)]">{stateCopy[result.state]}</span>}
      </div>

      {result ? (
        <div className="grid grid-cols-2 gap-px bg-[var(--separator)] max-sm:grid-cols-1">
          {result.checks.map((check) => {
            const presentation = checkPresentation[check.status];
            const Icon = presentation.icon;
            return <div className="flex gap-3 bg-[var(--surface)] p-3.5" key={check.id}><span className={`grid size-7 shrink-0 place-items-center rounded-md ${presentation.className}`}><Icon className="size-3.5" /></span><div className="min-w-0"><b className="block text-[10px]">{check.label}</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{check.detail}</p></div></div>;
          })}
        </div>
      ) : (
        <div className="px-4 py-6 text-center"><ScanLine className="mx-auto size-5 text-[var(--text-muted)]" /><p className="mb-0 mt-2 text-[10px] text-[var(--text-muted)]">No acceptance record yet. Running checks will not control or alter the device.</p></div>
      )}

      <div className="flex items-center justify-between gap-3 border-t border-[var(--separator)] px-4 py-3">
        <p className="m-0 text-[9px] text-[var(--text-muted)]">{result ? `Checked ${new Date(result.completed_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}` : "Safe to run while the device is in normal use"}</p>
        <button className="inline-flex min-h-9 shrink-0 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-3 text-[10px] font-semibold text-white disabled:opacity-50" disabled={run.isPending} onClick={() => run.mutate(deviceId, { onSuccess: onCompleted })} type="button">{run.isPending ? <LoaderCircle className="size-3.5 animate-spin" /> : <ScanLine className="size-3.5" />}{run.isPending ? "Checking…" : result ? "Run again" : "Run acceptance checks"}</button>
      </div>
      {run.isError && <p role="alert" className="m-0 border-t border-[var(--separator)] bg-[var(--danger-soft)] px-4 py-2.5 text-[9px] text-[var(--danger)]">Acceptance checks could not complete. Existing device state was not changed.</p>}
    </section>
  );
}

import { AlertTriangle, Check, CircleDashed, FlaskConical, LoaderCircle, ScanLine, ShieldCheck } from "lucide-react";
import type { AppData } from "../appTypes";
import Page from "../components/Page";
import { useCertificationsQuery } from "../queries/useCertificationsQuery";
import { useRunDeviceCertification } from "../queries/useRunDeviceCertification";

export default function CertificationsPage({ data }: { data: AppData }) {
  const certifications = useCertificationsQuery();
  const run = useRunDeviceCertification();
  const devices = data.home.rooms.flatMap((room) => room.devices.map((device) => ({ device, room })));
  const records = new Map((certifications.data ?? []).map((record) => [record.device_id, record]));
  const certified = [...records.values()].filter((record) => record.state === "certified").length;
  const awaiting = devices.length - certified;

  return (
    <Page title="Device acceptance" sub="Evidence before trust">
      <div className="mb-5 grid grid-cols-3 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] max-sm:grid-cols-1">
        {[{ label: "Devices", value: devices.length, icon: ScanLine }, { label: "Certified", value: certified, icon: ShieldCheck }, { label: "Awaiting evidence", value: awaiting, icon: CircleDashed }].map(({ label, value, icon: Icon }) => <div className="flex items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-sm:border-b max-sm:border-r-0 max-sm:last:border-b-0" key={label}><span className="grid size-9 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]"><Icon className="size-4" /></span><div><strong className="block text-lg leading-none">{value}</strong><small className="mt-1 block text-[9px] text-[var(--text-muted)]">{label}</small></div></div>)}
      </div>

      <section className="overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)]">
        <div className="border-b border-[var(--separator)] px-4 py-3"><h2 className="m-0 text-xs font-semibold">Installation evidence</h2><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Checks are read-only. A device is certified only from events this installation has actually observed.</p></div>
        {devices.map(({ device, room }) => {
          const record = records.get(device.id);
          const presentation = record?.state === "certified"
            ? { icon: Check, className: "bg-[var(--success-soft)] text-[var(--success)]", label: "Certified" }
            : record?.state === "blocked"
              ? { icon: AlertTriangle, className: "bg-[var(--danger-soft)] text-[var(--danger)]", label: "Blocked" }
              : record?.state === "test_only"
                ? { icon: FlaskConical, className: "bg-[var(--surface-muted)] text-[var(--text-muted)]", label: "Test only" }
                : { icon: CircleDashed, className: "bg-[color-mix(in_srgb,var(--warning)_10%,transparent)] text-[var(--warning)]", label: record ? "Needs evidence" : "Not checked" };
          const Icon = presentation.icon;
          const passed = record?.checks.filter((check) => check.status === "passed").length ?? 0;
          return <div className="flex min-w-0 items-center gap-3 border-b border-[var(--separator)] px-4 py-3 last:border-b-0" key={device.id}><span className={`grid size-9 shrink-0 place-items-center rounded-lg ${presentation.className}`}><Icon className="size-4" /></span><div className="min-w-0 flex-1"><b className="block truncate text-xs">{device.name}</b><small className="mt-0.5 block truncate text-[9px] text-[var(--text-muted)]">{room.name} · {device.metadata.manufacturer ?? device.metadata.integration ?? "Local"} {device.metadata.model ?? ""}</small></div><div className="hidden text-right sm:block"><b className="block text-[9px]">{presentation.label}</b><small className="text-[8px] text-[var(--text-muted)]">{record ? `${passed}/${record.checks.length} checks passed` : "No recorded evidence"}</small></div><button aria-label={`Run acceptance checks for ${device.name}`} className="inline-flex min-h-9 shrink-0 items-center gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={run.isPending} onClick={() => run.mutate(device.id)} type="button">{run.isPending && run.variables === device.id ? <LoaderCircle className="size-3 animate-spin" /> : <ScanLine className="size-3" />}{record ? "Check again" : "Check"}</button></div>;
        })}
        {certifications.isError && <p role="alert" className="m-0 px-4 py-5 text-center text-[10px] text-[var(--danger)]">Acceptance records are temporarily unavailable.</p>}
      </section>
    </Page>
  );
}

import { Activity, CheckCircle2, ChevronDown, Gauge, Settings2, Sparkles, TriangleAlert } from "lucide-react";
import { useMemo, useState } from "react";
import { formatPower } from "../energy";
import { useSetupEnergyMeter } from "../queries/useSetupEnergyMeter";
import type {
  EnergyMeterCandidate,
  EnergyMeterPlacement,
  EnergyMeterQuality,
  EnergyMeterSetup,
  EnergyMeterTopology,
} from "../types";

const placementLabels: Record<EnergyMeterPlacement, string> = {
  whole_home: "Whole home",
  panel: "Panel / consumer unit",
  circuit: "Circuit or power board",
  appliance: "Appliance or device",
};

const badgeTone = {
  accent: "bg-[var(--accent-soft)] text-[var(--accent)]",
  success: "bg-[var(--success-soft)] text-[var(--success)]",
  warning: "bg-[var(--warning-soft)] text-[var(--warning)]",
  danger: "bg-[var(--danger-soft)] text-[var(--danger)]",
};

const dotTone = {
  accent: "bg-[var(--accent)]",
  success: "bg-[var(--success)]",
  warning: "bg-[var(--warning)]",
  danger: "bg-[var(--danger)]",
};

export default function EnergyMeterSetupPanel({ topology }: { topology: EnergyMeterTopology }) {
  const setupById = useMemo(() => new Map(topology.setups.map((setup) => [setup.device_id, setup])), [topology.setups]);
  const qualityById = useMemo(() => new Map(topology.quality.map((quality) => [quality.device_id, quality])), [topology.quality]);
  const newMeters = topology.meters.filter((meter) => !setupById.has(meter.device_id));
  const configuredMeters = topology.meters.filter((meter) => setupById.has(meter.device_id));
  const coverage = topology.coverage;
  const scoreTone = coverage.score_percent >= 85 ? "success" : coverage.score_percent >= 55 ? "warning" : "danger";

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] mb-2.5 overflow-hidden p-0" aria-label="Meter setup and coverage">
      <div className="flex flex-wrap items-start gap-3 border-b border-[var(--separator)] px-4 py-3.5">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Gauge className="size-4" /></span>
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-sm font-semibold">Meter setup &amp; coverage</h2>
          <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Define what each meter covers. Haven checks recording gaps, stale data and nested totals before using them in forecasts.</p>
        </div>
        <span className={`rounded-full px-2.5 py-1 text-[9px] font-semibold ${badgeTone[scoreTone]}`}>{coverage.score_percent.toFixed(0)}% data quality</span>
      </div>

      <div className="grid grid-cols-4 divide-x divide-[var(--separator)] border-b border-[var(--separator)] max-[760px]:grid-cols-2 max-[760px]:divide-x-0">
        <CoverageMetric label="Live measured" value={`${coverage.live_measured_percent.toFixed(0)}%`} />
        <CoverageMetric label="Modelled" value={`${coverage.modelled_percent.toFixed(0)}%`} />
        <CoverageMetric label="24h recordings" value={`${coverage.recording_coverage_percent.toFixed(0)}%`} />
        <CoverageMetric label="Assigned" value={`${coverage.assigned_percent.toFixed(0)}%`} detail={coverage.unknown_power_w > 0 ? `${formatPower(coverage.unknown_power_w)} still unassigned` : "All current load assigned"} />
      </div>
      <details className="energy-disclosure [&>summary]:[list-style:none] [&>summary::-webkit-details-marker]:[display:none] [&[open]>summary_.energy-disclosure-action_svg]:[transform:rotate(180deg)] [&[open]>summary_.energy-disclosure-chevron]:[transform:rotate(180deg)]">
        <summary aria-label="Review meter setup and data checks" className="energy-disclosure-summary [display:flex] [min-height:54px] [align-items:center] [gap:12px] [padding:12px_16px] [cursor:pointer] [&:hover]:[background:var(--surface-muted)]">
          <span className="min-w-0 flex-1">
            <b className="block text-[10px]">{newMeters.length > 0 ? `${newMeters.length} new ${newMeters.length === 1 ? "meter" : "meters"} ready to set up` : `${configuredMeters.length} configured ${configuredMeters.length === 1 ? "meter" : "meters"}`}</b>
            <small className="mt-0.5 block text-[9px] text-[var(--text-muted)]">{coverage.issues.length > 0 ? `${coverage.issues.length} data ${coverage.issues.length === 1 ? "check" : "checks"} available` : "No recording issues detected"}</small>
          </span>
          <span className="energy-disclosure-action [display:inline-flex] [align-items:center] [gap:6px] [color:var(--text-muted)] [font-size:9px] [font-weight:600] [&_svg]:[width:14px] [&_svg]:[height:14px] [&_svg]:[transition:transform_160ms_ease] max-[720px]:[font-size:0]">Manage meters <ChevronDown /></span>
        </summary>

        {newMeters.length > 0 && (
          <div className="border-t border-[var(--separator)] bg-[var(--warning-soft)]/35 px-4 py-3">
            <div className="mb-2 flex items-center gap-2"><Sparkles className="size-3.5 text-[var(--warning)]" /><b className="text-[10px]">New meters</b></div>
            <div className="grid gap-2">
              {newMeters.map((meter) => <MeterSetupRow key={meter.device_id} meter={meter} quality={qualityById.get(meter.device_id)} setup={undefined} topology={topology} />)}
            </div>
          </div>
        )}

        {configuredMeters.length > 0 && (
          <div className="border-t border-[var(--separator)] px-4 py-3">
            <div className="mb-2 flex items-center gap-2"><CheckCircle2 className="size-3.5 text-[var(--success)]" /><b className="text-[10px]">Configured meters</b></div>
            <div className="grid gap-2">
              {configuredMeters.map((meter) => <MeterSetupRow key={meter.device_id} meter={meter} quality={qualityById.get(meter.device_id)} setup={setupById.get(meter.device_id)} topology={topology} />)}
            </div>
          </div>
        )}

        {coverage.issues.length > 0 && (
          <div className="border-t border-[var(--separator)] bg-[var(--surface-muted)]/35 px-4 py-3">
            <b className="mb-2 block text-[10px]">Data checks</b>
            <div className="grid gap-1.5">
              {coverage.issues.slice(0, 6).map((issue) => (
                <div className="flex items-start gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 py-2" key={`${issue.code}:${issue.device_id ?? "home"}:${issue.detail}`}>
                  {issue.severity === "critical" ? <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-[var(--danger)]" /> : <Activity className={`mt-0.5 size-3.5 shrink-0 ${issue.severity === "warning" ? "text-[var(--warning)]" : "text-[var(--accent)]"}`} />}
                  <span><b className="block text-[9px]">{issue.title}</b><small className="block text-[9px] leading-relaxed text-[var(--text-muted)]">{issue.detail}</small></span>
                </div>
              ))}
            </div>
          </div>
        )}
      </details>
    </section>
  );
}

function CoverageMetric({ label, value, detail }: { label: string; value: string; detail?: string }) {
  return <div className="min-w-0 px-4 py-3"><small className="block text-[8px] uppercase tracking-wide text-[var(--text-muted)]">{label}</small><b className="mt-1 block text-base">{value}</b>{detail && <small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">{detail}</small>}</div>;
}

function MeterSetupRow({ meter, quality, setup, topology }: { meter: EnergyMeterCandidate; quality?: EnergyMeterQuality; setup?: EnergyMeterSetup; topology: EnergyMeterTopology }) {
  const update = useSetupEnergyMeter();
  const currentParent = topology.links.find((link) => link.child_device_id === meter.device_id)?.parent_device_id ?? null;
  const suggestedParent = quality?.suggested_parent?.parent_device_id ?? null;
  const [editingDraft, setEditing] = useState<boolean | null>(null);
  const [placementDraft, setPlacement] = useState<EnergyMeterPlacement | null>(null);
  const [labelDraft, setLabel] = useState<string | null>(null);
  const [parentIdDraft, setParentId] = useState<string | null>(null);
  const editing = editingDraft ?? !setup;
  const placement = placementDraft ?? setup?.placement ?? "appliance";
  const label = labelDraft ?? setup?.label ?? meter.name;
  const parentId = parentIdDraft ?? currentParent ?? suggestedParent ?? "";
  const parents = topology.meters.filter((candidate) => candidate.device_id !== meter.device_id && !createsCycle(meter.device_id, candidate.device_id, topology));
  const statusLabel = quality?.status === "silent" ? "Silent" : quality?.status === "unusual" ? "Unusual" : quality?.status === "ready" ? "Healthy" : quality?.status === "learning" ? "Learning" : "New";
  const statusTone = quality?.status === "silent" ? "danger" : quality?.status === "unusual" ? "warning" : quality?.status === "ready" ? "success" : quality?.status === "new" ? "warning" : "accent";
  const save = () => update.mutate({
    deviceId: meter.device_id,
    input: { placement, label: label.trim() || null, parent_device_id: parentId || null },
  }, { onSuccess: () => setEditing(false) });

  return (
    <div className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3">
      <div className="flex items-center gap-3">
        <span className={`size-2 shrink-0 rounded-full ${dotTone[statusTone]}`} />
        <span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{setup?.label || meter.name}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{meter.room_name} · {formatPower(meter.power_w)} · {statusLabel}{quality ? ` · ${quality.recording_coverage_percent.toFixed(0)}% recorded` : ""}</small></span>
        {setup && <span className="rounded bg-[var(--surface-muted)] px-2 py-1 text-[8px] font-semibold text-[var(--text-muted)]">{placementLabels[setup.placement]}</span>}
        <button aria-label={`Set up ${meter.name}`} className="grid size-8 place-items-center rounded-md border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--accent)]" onClick={() => setEditing(!editing)} type="button"><Settings2 className="size-3.5" /></button>
      </div>
      {editing && (
        <div className="mt-3 grid grid-cols-[1fr_1fr_1fr_auto] items-end gap-2 border-t border-[var(--separator)] pt-3 max-[820px]:grid-cols-2 max-[540px]:grid-cols-1">
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">Display label<input aria-label={`${meter.name} label`} className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2.5 text-[9px] text-[var(--text)]" maxLength={120} onChange={(event) => setLabel(event.target.value)} value={label} /></label>
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">Measures<select aria-label={`${meter.name} placement`} className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2.5 text-[9px] text-[var(--text)]" onChange={(event) => setPlacement(event.target.value as EnergyMeterPlacement)} value={placement}>{Object.entries(placementLabels).map(([value, text]) => <option key={value} value={value}>{text}</option>)}</select></label>
          <label className="grid gap-1 text-[8px] text-[var(--text-muted)]">Fed by<select aria-label={`${meter.name} parent meter`} className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2.5 text-[9px] text-[var(--text)]" onChange={(event) => setParentId(event.target.value)} value={parentId}><option value="">Top level / no parent</option>{parents.map((parent) => <option key={parent.device_id} value={parent.device_id}>{parent.name} · {parent.room_name}</option>)}</select></label>
          <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] min-h-9" disabled={update.isPending || !topology.config_writable} onClick={save} type="button">{update.isPending ? "Saving…" : "Save setup"}</button>
          {quality?.suggested_parent && <p className="col-span-full m-0 text-[8px] text-[var(--text-muted)]"><Sparkles className="mr-1 inline size-3 text-[var(--accent)]" />Suggested parent: <b>{quality.suggested_parent.parent_name}</b> · {quality.suggested_parent.confidence_percent.toFixed(0)}% confidence. {quality.suggested_parent.reason}</p>}
          {update.isError && <p className="col-span-full m-0 text-[9px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
        </div>
      )}
    </div>
  );
}

function createsCycle(childId: string, parentId: string, topology: EnergyMeterTopology) {
  const parents = new Map(topology.links.map((link) => [link.child_device_id, link.parent_device_id]));
  let current: string | undefined = parentId;
  const seen = new Set<string>();
  while (current && !seen.has(current)) {
    if (current === childId) return true;
    seen.add(current);
    current = parents.get(current);
  }
  return false;
}

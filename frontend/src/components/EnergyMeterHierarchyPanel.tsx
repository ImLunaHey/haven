import { Cable, Plus, Trash2 } from "lucide-react";
import { useMemo, useState } from "react";
import type { EnergyMeterLink, EnergyMeterTopology } from "../types";
import { formatPower } from "../energy";
import { useUpdateEnergyMeterTopology } from "../queries/useUpdateEnergyMeterTopology";

export default function EnergyMeterHierarchyPanel({ topology }: { topology: EnergyMeterTopology }) {
  const update = useUpdateEnergyMeterTopology();
  const [childId, setChildId] = useState("");
  const [parentId, setParentId] = useState("");
  const meters = useMemo(
    () => new Map(topology.meters.map((meter) => [meter.device_id, meter])),
    [topology.meters],
  );
  const linkedChildren = new Set(topology.links.map((link) => link.child_device_id));
  const children = topology.meters.filter((meter) => !linkedChildren.has(meter.device_id));
  const selectedChild = childId;
  const parents = selectedChild ? topology.meters.filter((meter) => {
    return meter.device_id !== selectedChild
      && !createsCycle(selectedChild, meter.device_id, topology.links);
  }) : [];
  const selectedParent = parents.some((meter) => meter.device_id === parentId)
    ? parentId
    : "";

  const save = (links: EnergyMeterLink[]) => update.mutate({ links });
  const add = () => {
    if (!selectedChild || !selectedParent) return;
    save([...topology.links, {
      parent_device_id: selectedParent,
      child_device_id: selectedChild,
    }]);
    setChildId("");
    setParentId("");
  };

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] mb-2.5 p-0" aria-label="Meter hierarchy">
      <div className="flex items-start gap-3 border-b border-[var(--separator)] px-4 py-3.5">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Cable className="size-4" /></span>
        <div className="min-w-0 flex-1">
          <h2 className="m-0 text-sm font-semibold">Meter hierarchy</h2>
          <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Tell Haven which meters are downstream. Parent totals are counted once; child meters explain where that power went.</p>
        </div>
        <span className="rounded-full bg-[var(--surface-muted)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]">{topology.links.length} {topology.links.length === 1 ? "link" : "links"}</span>
      </div>

      {topology.links.length > 0 && (
        <div className="divide-y divide-[var(--separator)] px-4">
          {topology.links.map((link) => {
            const parent = meters.get(link.parent_device_id);
            const child = meters.get(link.child_device_id);
            return (
              <div className="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)_auto] items-center gap-3 py-3 max-[620px]:grid-cols-[minmax(0,1fr)_auto]" key={link.child_device_id}>
                <MeterLabel label="Downstream" name={child?.name ?? "Missing meter"} room={child?.room_name} power={child?.power_w} />
                <span className="text-[10px] font-semibold text-[var(--text-muted)] max-[620px]:hidden">fed by</span>
                <MeterLabel label="Parent total" name={parent?.name ?? "Missing meter"} room={parent?.room_name} power={parent?.power_w} />
                <button aria-label={`Remove ${child?.name ?? "meter"} from ${parent?.name ?? "parent"}`} className="grid size-8 place-items-center rounded-md border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" disabled={update.isPending || !topology.config_writable} onClick={() => save(topology.links.filter((candidate) => candidate.child_device_id !== link.child_device_id))} type="button"><Trash2 className="size-3.5" /></button>
              </div>
            );
          })}
        </div>
      )}

      <div className="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] items-end gap-3 bg-[var(--surface-muted)]/40 px-4 py-3 max-[680px]:grid-cols-1">
        {topology.meters.length < 2 ? (
          <p className="col-span-full m-0 text-[10px] text-[var(--text-muted)]">At least two load devices with live power meters are needed before one can be placed downstream of another.</p>
        ) : children.length === 0 ? (
          <p className="col-span-full m-0 text-[10px] text-[var(--text-muted)]">Every eligible meter already has a parent. Remove a link to reorganise the hierarchy.</p>
        ) : (
          <>
            <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Downstream meter
              <select className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)]" onChange={(event) => { setChildId(event.target.value); setParentId(""); }} value={selectedChild}>
                <option value="">Choose downstream meter</option>
                {children.map((meter) => <option key={meter.device_id} value={meter.device_id}>{meter.name} · {meter.room_name}</option>)}
              </select>
            </label>
            <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Fed by parent meter
              <select className="min-h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)]" disabled={!selectedChild} onChange={(event) => setParentId(event.target.value)} value={selectedParent}>
                <option value="">Choose parent meter</option>
                {parents.map((meter) => <option key={meter.device_id} value={meter.device_id}>{meter.name} · {meter.room_name}</option>)}
              </select>
            </label>
            <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] min-h-10" disabled={!selectedChild || !selectedParent || update.isPending || !topology.config_writable} onClick={add} type="button"><Plus className="size-3.5" />Add link</button>
          </>
        )}
      </div>
      {!topology.config_writable && <p className="m-0 px-4 py-2 text-[9px] text-[var(--warning)]">Start Haven with a writable configuration file to edit meter relationships.</p>}
      {update.isError && <p className="m-0 px-4 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    </section>
  );
}

function MeterLabel({ label, name, room, power }: { label: string; name: string; room?: string; power?: number }) {
  return <span className="min-w-0"><small className="block text-[8px] uppercase tracking-wide text-[var(--text-muted)]">{label}</small><b className="mt-0.5 block truncate text-[10px]">{name}</b><small className="block truncate text-[9px] text-[var(--text-muted)]">{room ?? "Unknown room"}{power == null ? "" : ` · ${formatPower(power)}`}</small></span>;
}

function createsCycle(childId: string, parentId: string, links: EnergyMeterLink[]) {
  const parents = new Map(links.map((link) => [link.child_device_id, link.parent_device_id]));
  let current: string | undefined = parentId;
  const seen = new Set<string>();
  while (current && !seen.has(current)) {
    if (current === childId) return true;
    seen.add(current);
    current = parents.get(current);
  }
  return false;
}

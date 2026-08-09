import { Activity, CircleAlert, KeyRound, LoaderCircle, RadioTower, RefreshCw, Router, ShieldCheck, Square, Unplug } from "lucide-react";
import { useState } from "react";
import { useZWaveControllerQuery } from "../queries/useZWaveControllerQuery";
import { useZWaveOperation } from "../queries/useZWaveOperation";
import ZWaveBackupControls from "./ZWaveBackupControls";

export default function ZWaveCommissioningPanel() {
  const statusQuery = useZWaveControllerQuery();
  const operation = useZWaveOperation();
  const [pin, setPin] = useState("");
  const [smartStart, setSmartStart] = useState("");
  const status = statusQuery.data;

  if (statusQuery.isPending) return <div className="mt-3 flex items-center gap-2 rounded-lg border border-[var(--separator)] p-4 text-[10px] text-[var(--text-muted)]"><LoaderCircle className="size-3.5 animate-spin" />Starting the Z-Wave controller…</div>;
  if (statusQuery.isError || !status) return <div className="mt-3 flex items-center gap-2 rounded-lg border border-[var(--separator)] p-4 text-[10px] text-[var(--text-muted)]"><CircleAlert className="size-3.5" />Z-Wave setup is temporarily unavailable.</div>;

  const active = status.state === "including" || status.state === "excluding" || status.state === "healing";
  const ready = status.state === "ready";
  const pinValid = pin.length === 0 || /^\d{5}$/.test(pin);

  return <section className="mt-3 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)]" aria-label="Z-Wave setup">
    <div className="flex items-start gap-3 p-4">
      <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${active ? "bg-[color-mix(in_srgb,var(--success)_14%,transparent)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{active ? <RadioTower className="size-4 animate-pulse" /> : <ShieldCheck className="size-4" />}</span>
      <div className="min-w-0 flex-1"><div className="flex flex-wrap items-center justify-between gap-2"><b className="text-[11px]">Z-Wave network</b><span className="text-[9px] capitalize text-[var(--text-muted)]">{status.state}</span></div><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{status.detail}</p><div className="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-[9px] text-[var(--text-muted)]"><span>{status.nodes.length} node{status.nodes.length === 1 ? "" : "s"}</span>{status.home_id && <span>Network {status.home_id}</span>}{status.driver_version && <span>Driver {status.driver_version}</span>}</div></div>
    </div>

    <div className="grid gap-3 border-t border-[var(--separator)] p-4 sm:grid-cols-2">
      <div className="rounded-lg bg-[var(--surface-muted)] p-3"><div className="flex items-center gap-2"><KeyRound className="size-3.5 text-[var(--accent)]" /><b className="text-[10px]">Pair nearby device</b></div><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Enter the five-digit S2 PIN printed on secure devices. Leave it blank for older devices without one.</p><div className="mt-3 flex gap-2"><input aria-label="Z-Wave S2 PIN" className="min-h-9 min-w-0 flex-1 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] tracking-[0.18em] text-[var(--text)]" inputMode="numeric" maxLength={5} placeholder="12345" value={pin} onChange={(event) => setPin(event.target.value.replace(/\D/g, ""))} /><button className="min-h-9 shrink-0 rounded-md bg-[var(--accent)] px-3 text-[9px] font-semibold text-white disabled:opacity-40" disabled={!ready || operation.isPending || !pinValid} onClick={() => operation.mutate({ operation: "start_inclusion", pin: pin || null })} type="button">Pair</button></div></div>
      <div className="rounded-lg bg-[var(--surface-muted)] p-3"><div className="flex items-center gap-2"><Router className="size-3.5 text-[var(--accent)]" /><b className="text-[10px]">SmartStart</b></div><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Paste the complete QR payload. Haven validates its DSK and requested security classes locally.</p><div className="mt-3 flex gap-2"><input aria-label="Z-Wave SmartStart code" className="min-h-9 min-w-0 flex-1 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)]" placeholder="90…" value={smartStart} onChange={(event) => setSmartStart(event.target.value)} /><button className="min-h-9 shrink-0 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-40" disabled={!ready || operation.isPending || smartStart.trim().length < 20} onClick={() => operation.mutate({ operation: "provision_smartstart", qr_code: smartStart.trim() }, { onSuccess: () => setSmartStart("") })} type="button">Provision</button></div></div>
    </div>

    <div className="flex flex-wrap items-center gap-2 border-t border-[var(--separator)] px-4 py-3">
      <span className="mr-auto min-w-0 truncate text-[9px] text-[var(--text-muted)]" title={status.serial_port}>{status.serial_port}</span>
      {active ? <button className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={operation.isPending} onClick={() => operation.mutate({ operation: "stop" })} type="button"><Square className="size-3" />Stop {status.state}</button> : <><button className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={!ready || operation.isPending} onClick={() => operation.mutate({ operation: "start_exclusion" })} type="button"><Unplug className="size-3" />Remove device</button><button className="inline-flex min-h-9 items-center gap-1.5 rounded-md border border-[var(--separator)] px-3 text-[9px] font-semibold disabled:opacity-50" disabled={!ready || operation.isPending || status.nodes.length === 0} onClick={() => operation.mutate({ operation: "heal" })} type="button"><Activity className="size-3" />Rebuild routes</button></>}
    </div>

    {status.nodes.length > 0 && <div className="border-t border-[var(--separator)]"><div className="px-4 pt-3 text-[9px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">Paired nodes</div><div className="grid gap-2 p-4 sm:grid-cols-2">{status.nodes.map((node) => <div className="flex min-w-0 items-center gap-3 rounded-lg bg-[var(--surface-muted)] p-3" key={node.node_id}><span className={`grid size-8 shrink-0 place-items-center rounded-md ${node.ready ? "bg-[color-mix(in_srgb,var(--success)_12%,transparent)] text-[var(--success)]" : "bg-[var(--surface)] text-[var(--text-muted)]"}`}><RadioTower className="size-3.5" /></span><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{node.name}</b><small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">Node {node.node_id} · {node.secure ? "S2/S0 secure" : "No security"}{node.manufacturer ? ` · ${node.manufacturer}` : ""}</small></span><button aria-label={`Ping ${node.name}`} className="grid size-9 shrink-0 place-items-center rounded-md border border-[var(--separator)] text-[var(--text-muted)] disabled:opacity-40" disabled={!ready || operation.isPending} onClick={() => operation.mutate({ operation: "ping", node_id: node.node_id })} type="button"><RefreshCw className="size-3" /></button></div>)}</div></div>}
    <ZWaveBackupControls />
    {operation.isError && <p role="alert" className="m-0 border-t border-[var(--separator)] px-4 py-2.5 text-[9px] text-[var(--danger)]">{operation.error.message}</p>}
  </section>;
}

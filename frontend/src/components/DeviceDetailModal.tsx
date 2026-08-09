import { Activity, Battery, Clock, Cpu, MapPin, Radio, Workflow, X } from "lucide-react";
import { useEffect, useState } from "react";
import type { Automation, Device, Room, Scene } from "../types";
import {
  deviceIcon,
  formatCapabilityValue,
  historicalCapabilities,
  relatedAutomations,
  relatedScenes,
} from "../devicePresentation";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
import MiniChart from "./MiniChart";

export default function DeviceDetailModal({
  device,
  room,
  automations,
  scenes,
  onClose,
}: {
  device: Device;
  room: Room;
  automations: Automation[];
  scenes: Scene[];
  onClose: () => void;
}) {
  const historyCapabilities = historicalCapabilities(device);
  const [historyCapabilityId, setHistoryCapabilityId] = useState(historyCapabilities[0]?.id ?? null);
  const historyCapability = historyCapabilities.find((capability) => capability.id === historyCapabilityId) ?? historyCapabilities[0];
  const linkedAutomations = relatedAutomations(device, automations);
  const linkedScenes = relatedScenes(device, scenes);
  const writable = device.capabilities.filter((capability) => capability.writable);
  const battery = device.capabilities.find((capability) => capability.kind === "battery");
  const DeviceIcon = deviceIcon(device);

  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [onClose]);

  const lastSeen = device.metadata.last_seen
    ? new Date(device.metadata.last_seen).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })
    : "Not reported";

  return (
    <div className="fixed inset-0 z-50 grid place-items-center p-4 max-[720px]:items-end max-[720px]:p-0" role="presentation">
      <button className="absolute inset-0 border-0 bg-black/45 backdrop-blur-[2px]" aria-label="Close device details" onClick={onClose} />
      <section className="relative z-1 max-h-[min(820px,92vh)] w-full max-w-3xl overflow-y-auto rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-[720px]:max-h-[90vh] max-[720px]:rounded-b-none" role="dialog" aria-modal="true" aria-labelledby="device-detail-title">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><DeviceIcon className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 id="device-detail-title" className="m-0 truncate text-base font-semibold">{device.name}</h2>
            <p className="m-0 mt-0.5 flex items-center gap-1 text-[11px] text-[var(--text-muted)]"><MapPin className="size-3" />{room.name} · {device.available ? "Online" : "Unavailable"}</p>
          </div>
          <button className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button>
        </header>

        <div className="p-4">
          <div className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] max-sm:grid-cols-2">
            {[
              [Radio, "Status", device.available ? "Online" : "Unavailable"],
              [Activity, "Capabilities", String(device.capabilities.length)],
              [Battery, "Battery", battery ? formatCapabilityValue(battery) : "Not reported"],
              [Clock, "Last seen", lastSeen],
            ].map(([Icon, label, value]) => {
              const SummaryIcon = Icon as typeof Radio;
              return (
                <div key={String(label)} className="min-w-0 border-r border-[var(--separator)] p-3 last:border-r-0 max-sm:border-b max-sm:[&:nth-child(2)]:border-r-0 max-sm:[&:nth-last-child(-n+2)]:border-b-0">
                  <SummaryIcon className="mb-2 size-3.5 text-[var(--text-muted)]" />
                  <strong className="block truncate text-xs">{String(value)}</strong>
                  <small className="text-[9px] text-[var(--text-muted)]">{String(label)}</small>
                </div>
              );
            })}
          </div>

          <section className="mt-5">
            <div className="mb-2 flex items-center justify-between">
              <h3 className="m-0 text-xs font-semibold">Live state</h3>
              <span className="inline-flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><i className={`size-1.5 rounded-full ${device.available ? "bg-emerald-500" : "bg-amber-500"}`} />Live</span>
            </div>
            <div className="grid grid-cols-3 overflow-hidden rounded-lg border border-[var(--separator)] max-sm:grid-cols-2">
              {device.capabilities.map((capability) => (
                <div key={capability.id} className="min-w-0 border-b border-r border-[var(--separator)] p-3 last:border-b-0 [&:nth-child(3n)]:border-r-0 max-sm:[&:nth-child(3n)]:border-r max-sm:[&:nth-child(2n)]:border-r-0">
                  <strong className="block truncate text-sm">{formatCapabilityValue(capability)}</strong>
                  <small className="block truncate text-[9px] capitalize text-[var(--text-muted)]">{capability.name.replaceAll("_", " ")}</small>
                </div>
              ))}
            </div>
          </section>

          <section className="mt-5 rounded-lg border border-[var(--separator)]">
            <div className="flex items-center justify-between border-b border-[var(--separator)] px-4 py-3">
              <div><h3 className="m-0 flex items-center gap-2 text-xs font-semibold"><Workflow className="size-3.5 text-[var(--accent)]" />Automated behaviour</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">What Haven does with this device automatically</p></div>
              <span className="text-[10px] text-[var(--text-muted)]">{linkedAutomations.length} rules · {linkedScenes.length} scenes</span>
            </div>
            <div className="grid grid-cols-2 gap-px bg-[var(--separator)] max-sm:grid-cols-1">
              <div className="bg-[var(--surface)] p-4">
                <p className="mb-2 text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">Automations</p>
                {linkedAutomations.length ? linkedAutomations.map((automation) => (
                  <div key={automation.id} className="mb-2 flex items-center justify-between gap-3 last:mb-0"><span className="truncate text-xs">{automation.name}</span><small className={automation.enabled ? "text-emerald-500" : "text-[var(--text-muted)]"}>{automation.enabled ? "Active" : "Paused"}</small></div>
                )) : <p className="m-0 text-[11px] text-[var(--text-muted)]">No automation uses this device yet.</p>}
              </div>
              <div className="bg-[var(--surface)] p-4">
                <p className="mb-2 text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">Scenes</p>
                {linkedScenes.length ? linkedScenes.map((scene) => <div key={scene.id} className="mb-2 truncate text-xs last:mb-0">{scene.name}</div>) : <p className="m-0 text-[11px] text-[var(--text-muted)]">No scene includes this device yet.</p>}
              </div>
            </div>
          </section>

          {historyCapability && (
            <section className="mt-5 rounded-lg border border-[var(--separator)] p-4">
              <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div><h3 className="m-0 text-xs font-semibold">History</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Last 24 hours from Haven’s local history</p></div>
                <div className="flex flex-wrap rounded-md bg-[var(--surface-muted)] p-1">
                  {historyCapabilities.map((capability) => (
                    <button key={capability.id} type="button" aria-pressed={historyCapability.id === capability.id} onClick={() => setHistoryCapabilityId(capability.id)} className={`rounded px-2.5 py-1 text-[9px] capitalize ${historyCapability.id === capability.id ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "text-[var(--text-muted)]"}`}>{capability.name.replaceAll("_", " ")}</button>
                  ))}
                </div>
              </div>
              <div className="h-40"><MiniChart capability={historyCapability} /></div>
            </section>
          )}

          {writable.length > 0 && (
            <section className="mt-5">
              <div className="mb-2"><h3 className="m-0 text-xs font-semibold">Manual override</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Temporary direct control when you need it</p></div>
              <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">
                {writable.map((capability) => (
                  <div key={capability.id} className="flex min-w-0 items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3">
                    <div className="min-w-0 flex-1"><b className="block truncate text-xs capitalize">{capability.name.replaceAll("_", " ")}</b><small className="text-[9px] text-[var(--text-muted)]">{formatCapabilityValue(capability)}</small></div>
                    <DeviceCapabilityControl device={device} capability={capability} />
                  </div>
                ))}
              </div>
            </section>
          )}

          <details className="mt-5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
            <summary className="flex cursor-pointer list-none items-center gap-2 text-xs font-semibold"><Cpu className="size-3.5 text-[var(--text-muted)]" />Advanced details</summary>
            <dl className="mt-4 grid grid-cols-2 gap-x-6 gap-y-3 text-xs max-sm:grid-cols-1">
              <div><dt className="text-[var(--text-muted)]">Manufacturer</dt><dd className="mt-1 font-medium">{device.metadata.manufacturer ?? "Unknown"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Model</dt><dd className="mt-1 font-medium">{device.metadata.model ?? "Unknown"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Integration</dt><dd className="mt-1 font-medium">{device.metadata.integration ?? "Native"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Protocol</dt><dd className="mt-1 font-medium">{device.metadata.protocol ?? "Local"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Address</dt><dd className="mt-1 break-all font-mono text-[10px]">{device.metadata.address ?? "Not exposed"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Device ID</dt><dd className="mt-1 break-all font-mono text-[10px]">{device.id}</dd></div>
            </dl>
          </details>
        </div>
      </section>
    </div>
  );
}

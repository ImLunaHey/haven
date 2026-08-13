import { Activity, AlertTriangle, Battery, CheckCircle2, Clock, Cpu, History, LockKeyhole, MapPin, Radio, Workflow, X } from "lucide-react";
import { useEffect, useState } from "react";
import type { Automation, Device, Scene } from "../types";
import {
  deviceIcon,
  formatCapabilityStateValue,
  formatCapabilityValue,
  historicalCapabilities,
  relatedAutomations,
  relatedScenes,
} from "../devicePresentation";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
import CleanerControls from "./CleanerControls";
import CapabilityHistoryChart from "./CapabilityHistoryChart";
import { useDeviceDetailQuery } from "../queries/useDeviceDetailQuery";
import DeviceFirmwareUpdate from "./DeviceFirmwareUpdate";
import DeviceCertificationPanel from "./DeviceCertificationPanel";
import PrinterStatusPanel from "./PrinterStatusPanel";
import HostPowerPanel from "./HostPowerPanel";
import MediaRemotePanel from "./MediaRemotePanel";
import LightingDevicePanel from "./LightingDevicePanel";
import UpsStatusPanel from "./UpsStatusPanel";
import SanitisingCyclePanel from "./SanitisingCyclePanel";
import LightZonePanel from "./LightZonePanel";
import SwitchChannelPanel from "./SwitchChannelPanel";
import LightMatrixPanel from "./LightMatrixPanel";
import LightingEffectPanel from "./LightingEffectPanel";
import ButtonConfigurationPanel from "./ButtonConfigurationPanel";
import RotaryControllerPanel from "./RotaryControllerPanel";
import DualButtonControllerPanel from "./DualButtonControllerPanel";
import { isLightingPanelCapability, supportsLightingDevicePanel } from "./lightingDevicePanelCapabilities";
import { deviceControlPolicy } from "../domain";
import DeviceSettingsPanel from "./DeviceSettingsPanel";

export default function DeviceDetailModal({
  device,
  locationName,
  service = false,
  automations,
  scenes,
  onClose,
}: {
  device: Device;
  locationName: string;
  service?: boolean;
  automations: Automation[];
  scenes: Scene[];
  onClose: () => void;
}) {
  const historyCapabilities = historicalCapabilities(device);
  const detail = useDeviceDetailQuery(device.id);
  const preferredHistoryCapability = historyCapabilities.find((capability) => capability.kind === "power") ?? historyCapabilities[0];
  const [historyCapabilityId, setHistoryCapabilityId] = useState(preferredHistoryCapability?.id ?? null);
  const historyCapability = historyCapabilities.find((capability) => capability.id === historyCapabilityId) ?? historyCapabilities[0];
  const linkedAutomations = detail.data
    ? automations.filter((automation) => detail.data.automation_ids.includes(automation.id))
    : relatedAutomations(device, automations);
  const linkedScenes = detail.data
    ? scenes.filter((scene) => detail.data.scene_ids.includes(scene.id))
    : relatedScenes(device, scenes);
  const cleanerKinds = new Set(["vacuum_command", "vacuum_fan_speed", "vacuum_areas", "lawn_mower_command", "remote_command", "ups_command", "sanitising_cycle", "sanitising_duration", "sanitising_indicator", "light_zones", "light_matrix", "lighting_effect", "switch_channel", "button_configuration"]);
  const isCleaner = device.capabilities.some((capability) => ["vacuum_state", "lawn_mower_state"].includes(capability.kind));
  const hasLightingPanel = supportsLightingDevicePanel(device);
  const controlPolicy = deviceControlPolicy(device);
  const allowsNormalControl = controlPolicy === "controllable";
  const directControls = device.capabilities.filter((capability) => capability.writable && !cleanerKinds.has(capability.kind) && (!hasLightingPanel || !isLightingPanelCapability(capability)));
  const writable = allowsNormalControl ? directControls : [];
  const protectedWritable = controlPolicy === "protected" ? directControls : [];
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
      <section className="relative z-1 max-h-[min(820px,92vh)] w-full max-w-3xl overflow-x-hidden overflow-y-auto rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-[720px]:max-h-[90vh] max-[720px]:rounded-b-none" role="dialog" aria-modal="true" aria-labelledby="device-detail-title">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><DeviceIcon className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 id="device-detail-title" className="m-0 truncate text-base font-semibold">{device.name}</h2>
            <p className="m-0 mt-0.5 flex items-center gap-1 text-[11px] text-[var(--text-muted)]"><MapPin className="size-3" />{locationName} · {device.available ? "Online" : "Unavailable"}</p>
          </div>
          <button className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button>
        </header>

        <div className="min-w-0 p-4">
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

          <DeviceSettingsPanel device={device} />

          {controlPolicy !== "controllable" && (
            <div className="mt-5 flex gap-3 rounded-lg border border-amber-500/35 bg-amber-500/8 p-4">
              <LockKeyhole className="mt-0.5 size-4 shrink-0 text-amber-500" />
              <div><strong className="block text-xs">{controlPolicy === "monitor_only" ? "Monitoring only" : "Protected control"}</strong><p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">{controlPolicy === "monitor_only" ? "Haven records this device’s telemetry but rejects manual, scene, automation, and API commands." : "Scenes and automations cannot operate this device. An owner must confirm every manual command."}</p></div>
            </div>
          )}

          {device.capabilities.some((capability) => capability.name.toLowerCase() === "printer state") && <PrinterStatusPanel device={device} />}
          {device.capabilities.some((capability) => capability.name.toLowerCase() === "under-voltage detected") && <HostPowerPanel device={device} />}
          {allowsNormalControl && device.capabilities.some((capability) => capability.kind === "remote_command" && capability.name.toLowerCase() === "remote") && <MediaRemotePanel device={device} />}
          {allowsNormalControl && hasLightingPanel && <LightingDevicePanel device={device} />}
          {device.metadata.protocol === "nut" && <UpsStatusPanel device={device} />}
          {allowsNormalControl && device.capabilities.some((capability) => capability.kind === "sanitising_cycle") && <SanitisingCyclePanel device={device} />}
          {allowsNormalControl && device.capabilities.some((capability) => capability.kind === "light_zones") && <LightZonePanel device={device} />}
          {allowsNormalControl && <SwitchChannelPanel device={device} />}
          {allowsNormalControl && <LightMatrixPanel device={device} />}
          {allowsNormalControl && <LightingEffectPanel device={device} />}
          {allowsNormalControl && <ButtonConfigurationPanel device={device} />}
          <RotaryControllerPanel device={device} />
          <DualButtonControllerPanel device={device} />

          <section className="mt-5 rounded-lg border border-[var(--separator)]" aria-busy={detail.isLoading}>
            <div className="border-b border-[var(--separator)] px-4 py-3">
              <h3 className="m-0 text-xs font-semibold">Device health</h3>
              <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Local diagnostics from live telemetry and the integration</p>
            </div>
            <div className="grid gap-px bg-[var(--separator)] sm:grid-cols-2">
              {detail.isLoading && <p className="m-0 bg-[var(--surface)] p-4 text-[11px] text-[var(--text-muted)]">Checking this device…</p>}
              {detail.isError && <p className="m-0 bg-[var(--surface)] p-4 text-[11px] text-amber-600">Diagnostics will return when the backend reconnects.</p>}
              {detail.data?.diagnostics.map((diagnostic) => {
                const healthy = diagnostic.severity === "info";
                const DiagnosticIcon = healthy ? CheckCircle2 : AlertTriangle;
                return (
                  <div key={`${diagnostic.code}-${diagnostic.label}`} className="flex gap-3 bg-[var(--surface)] p-4">
                    <DiagnosticIcon className={`mt-0.5 size-4 shrink-0 ${healthy ? "text-emerald-500" : diagnostic.severity === "critical" ? "text-red-500" : "text-amber-500"}`} />
                    <div className="min-w-0"><strong className="block text-xs">{diagnostic.label}</strong><p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">{diagnostic.detail}</p></div>
                  </div>
                );
              })}
            </div>
          </section>

          {!service && <div className="mt-5"><DeviceCertificationPanel deviceId={device.id} /></div>}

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

          {allowsNormalControl && isCleaner && <CleanerControls device={device} automationCount={linkedAutomations.filter((automation) => automation.enabled).length} />}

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
            <section className="mt-5 w-full min-w-0 max-w-full overflow-hidden rounded-lg border border-[var(--separator)] p-4">
              <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div className="min-w-0"><h3 className="m-0 text-xs font-semibold">History</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Last 24 hours from Haven’s local history</p></div>
                <div className="flex w-fit min-w-0 max-w-full flex-wrap rounded-md bg-[var(--surface-muted)] p-1">
                  {historyCapabilities.map((capability) => (
                    <button key={capability.id} type="button" aria-pressed={historyCapability.id === capability.id} onClick={() => setHistoryCapabilityId(capability.id)} className={`rounded px-2.5 py-1 text-[9px] capitalize ${historyCapability.id === capability.id ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "text-[var(--text-muted)]"}`}>{capability.name.replaceAll("_", " ")}</button>
                  ))}
                </div>
              </div>
              <CapabilityHistoryChart capability={historyCapability} />
            </section>
          )}

          <section className="mt-5 rounded-lg border border-[var(--separator)]">
            <div className="flex items-center justify-between border-b border-[var(--separator)] px-4 py-3">
              <div><h3 className="m-0 flex items-center gap-2 text-xs font-semibold"><History className="size-3.5 text-[var(--accent)]" />Recent activity</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Commands, telemetry, and availability from the local event stream</p></div>
              <span className="text-[9px] text-[var(--text-muted)]">{detail.data?.events.length ?? 0} events</span>
            </div>
            <div className="max-h-64 overflow-y-auto">
              {detail.data?.events.map((event) => (
                <div key={event.id} className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 border-b border-[var(--separator)] px-4 py-3 last:border-b-0">
                  <div className="min-w-0"><strong className="block truncate text-[11px]">{event.capability_name ?? event.event_type.replaceAll("_", " ")}</strong><span className="mt-0.5 block truncate text-[9px] capitalize text-[var(--text-muted)]">{event.source.replaceAll("_", " ")}{event.value !== null ? ` · ${formatCapabilityStateValue(event.value)}` : ""}</span></div>
                  <time className="text-[9px] text-[var(--text-muted)]" dateTime={event.timestamp}>{new Date(event.timestamp).toLocaleString([], { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" })}</time>
                </div>
              ))}
              {!detail.isLoading && !detail.data?.events.length && <p className="m-0 px-4 py-6 text-center text-[11px] text-[var(--text-muted)]">Activity will appear as this device reports and Haven acts.</p>}
            </div>
          </section>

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

          {protectedWritable.length > 0 && (
            <section className="mt-5">
              <div className="mb-2"><h3 className="m-0 text-xs font-semibold">Protected manual control</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Each command requires explicit confirmation and is never available to scenes or automations.</p></div>
              <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">
                {protectedWritable.map((capability) => (
                  <div key={capability.id} className="flex min-w-0 items-center gap-3 rounded-lg border border-amber-500/35 bg-amber-500/5 p-3">
                    <div className="min-w-0 flex-1"><b className="block truncate text-xs capitalize">{capability.name.replaceAll("_", " ")}</b><small className="text-[9px] text-[var(--text-muted)]">{formatCapabilityValue(capability)}</small></div>
                    <DeviceCapabilityControl device={device} capability={capability} protectedOverride />
                  </div>
                ))}
              </div>
            </section>
          )}

          {device.metadata.protocol === "zigbee" && <DeviceFirmwareUpdate device={device} />}

          <details className="mt-5 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
            <summary className="flex cursor-pointer list-none items-center gap-2 text-xs font-semibold"><Cpu className="size-3.5 text-[var(--text-muted)]" />Advanced details</summary>
            <dl className="mt-4 grid grid-cols-2 gap-x-6 gap-y-3 text-xs max-sm:grid-cols-1">
              <div><dt className="text-[var(--text-muted)]">Manufacturer</dt><dd className="mt-1 font-medium">{device.metadata.manufacturer ?? "Unknown"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Model</dt><dd className="mt-1 font-medium">{device.metadata.model ?? "Unknown"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Integration</dt><dd className="mt-1 font-medium">{device.metadata.integration ?? "Native"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Protocol</dt><dd className="mt-1 font-medium">{device.metadata.protocol ?? "Local"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Control policy</dt><dd className="mt-1 font-medium capitalize">{controlPolicy.replaceAll("_", " ")}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Address</dt><dd className="mt-1 break-all font-mono text-[10px]">{device.metadata.address ?? "Not exposed"}</dd></div>
              <div><dt className="text-[var(--text-muted)]">Device ID</dt><dd className="mt-1 break-all font-mono text-[10px]">{device.id}</dd></div>
            </dl>
          </details>
        </div>
      </section>
    </div>
  );
}

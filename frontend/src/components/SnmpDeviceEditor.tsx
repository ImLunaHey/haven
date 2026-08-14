import { Plus, Trash2 } from "lucide-react";
import type { SnmpAuthProtocol, SnmpPrivacyProtocol, SnmpVersion } from "../types";
import SnmpCapabilityEditor from "./SnmpCapabilityEditor";
import SnmpTrackerEditor from "./SnmpTrackerEditor";
import { newSnmpCapability, newSnmpTracker, type SnmpDeviceDraft } from "./snmpIntegrationDraft";

const fieldClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)]";

export default function SnmpDeviceEditor({
  device,
  index,
  onChange,
  onRemove,
}: {
  device: SnmpDeviceDraft;
  index: number;
  onChange: (device: SnmpDeviceDraft) => void;
  onRemove: () => void;
}) {
  const label = `SNMP device ${index + 1}`;
  const set = <K extends keyof SnmpDeviceDraft>(key: K, value: SnmpDeviceDraft[K]) => onChange({ ...device, [key]: value });
  const setVersion = (version: SnmpVersion) => onChange({
    ...device,
    version,
    community: version === "v3" ? "" : device.community,
    community_configured: version === "v3" ? false : device.community_configured,
    username: version === "v3" ? device.username : "",
    auth_protocol: version === "v3" ? device.auth_protocol : null,
    auth_password: version === "v3" ? device.auth_password : "",
    auth_password_configured: version === "v3" ? device.auth_password_configured : false,
    privacy_protocol: version === "v3" ? device.privacy_protocol : null,
    privacy_password: version === "v3" ? device.privacy_password : "",
    privacy_password_configured: version === "v3" ? device.privacy_password_configured : false,
    context_name: version === "v3" ? device.context_name : "",
  });
  const setAuthentication = (authProtocol: SnmpAuthProtocol | null) => onChange({
    ...device,
    auth_protocol: authProtocol,
    auth_password: authProtocol ? device.auth_password : "",
    auth_password_configured: authProtocol ? device.auth_password_configured : false,
    privacy_protocol: authProtocol ? device.privacy_protocol : null,
    privacy_password: authProtocol ? device.privacy_password : "",
    privacy_password_configured: authProtocol ? device.privacy_password_configured : false,
  });
  const updateCapability = (capabilityIndex: number, capability: SnmpDeviceDraft["capabilities"][number]) => set("capabilities", device.capabilities.map((current, currentIndex) => currentIndex === capabilityIndex ? capability : current));
  const updateTracker = (trackerIndex: number, tracker: SnmpDeviceDraft["trackers"][number]) => set("trackers", device.trackers.map((current, currentIndex) => currentIndex === trackerIndex ? tracker : current));

  return <article className="grid min-w-0 gap-4 rounded-xl border border-[var(--separator)] p-4">
    <header className="flex min-w-0 items-center gap-3"><div className="min-w-0 flex-1"><b className="block truncate text-xs">{device.name || `Device ${index + 1}`}</b><small className="text-[9px] text-[var(--text-muted)]">{device.version.toUpperCase()} · {device.host || "Address required"}</small></div><button aria-label={`Remove ${label}`} className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] text-[var(--danger)]" onClick={onRemove} type="button"><Trash2 className="size-4" /></button></header>
    <div className="grid min-w-0 grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Name<input aria-label={`${label} name`} className={fieldClass} value={device.name} onChange={(event) => set("name", event.target.value)} /></label><label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Stable ID<input aria-label={`${label} ID`} className={`${fieldClass} font-mono`} value={device.id} onChange={(event) => set("id", event.target.value)} /></label></div>
    <div className="grid min-w-0 grid-cols-[2fr_0.7fr_1fr] gap-2 max-sm:grid-cols-1"><label className="grid min-w-0 gap-1 text-[9px] text-[var(--text-muted)]">Host or IP<input aria-label={`${label} host`} className={`${fieldClass} font-mono`} placeholder="ups.local" value={device.host} onChange={(event) => set("host", event.target.value)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Port<input aria-label={`${label} port`} className={fieldClass} max={65535} min={1} type="number" value={device.port} onChange={(event) => set("port", event.target.valueAsNumber)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Version<select aria-label={`${label} version`} className={fieldClass} value={device.version} onChange={(event) => setVersion(event.target.value as SnmpVersion)}><option value="v3">SNMPv3</option><option value="v2c">SNMPv2c</option><option value="v1">SNMPv1</option></select></label></div>
    {/* react-doctor-disable-next-line react-doctor/insecure-crypto-risk -- legacy SNMPv3 choices are labelled compatibility options; AES/SHA remain preferred */}
    {device.version !== "v3" ? <label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Community string<input aria-label={`${label} community`} className={`${fieldClass} font-mono`} placeholder={device.community_configured ? "Stored — enter to replace" : "Required"} type="password" value={device.community} onChange={(event) => set("community", event.target.value)} /></label> : <div className="grid min-w-0 gap-3 rounded-xl bg-[var(--surface-muted)] p-3"><div className="grid min-w-0 grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Username<input aria-label={`${label} username`} className={fieldClass} value={device.username} onChange={(event) => set("username", event.target.value)} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Context <span>(optional)</span><input aria-label={`${label} context`} className={fieldClass} value={device.context_name} onChange={(event) => set("context_name", event.target.value)} /></label></div><div className="grid min-w-0 grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Authentication<select aria-label={`${label} authentication protocol`} className={fieldClass} value={device.auth_protocol ?? ""} onChange={(event) => setAuthentication((event.target.value || null) as SnmpAuthProtocol | null)}><option value="">None</option><option value="sha256">SHA-256</option><option value="sha512">SHA-512</option><option value="sha384">SHA-384</option><option value="sha224">SHA-224</option><option value="sha1">SHA-1</option><option value="md5">MD5 (legacy)</option></select></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Authentication password<input aria-label={`${label} authentication password`} className={`${fieldClass} font-mono`} disabled={!device.auth_protocol} placeholder={device.auth_password_configured ? "Stored — enter to replace" : "Required when authentication is enabled"} type="password" value={device.auth_password} onChange={(event) => set("auth_password", event.target.value)} /></label></div><div className="grid min-w-0 grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Privacy<select aria-label={`${label} privacy protocol`} className={fieldClass} disabled={!device.auth_protocol} value={device.privacy_protocol ?? ""} onChange={(event) => set("privacy_protocol", (event.target.value || null) as SnmpPrivacyProtocol | null)}><option value="">None</option><option value="aes128">AES-128</option><option value="aes192">AES-192</option><option value="aes256">AES-256</option><option value="des3">3DES (legacy)</option><option value="des">DES (legacy)</option></select></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Privacy password<input aria-label={`${label} privacy password`} className={`${fieldClass} font-mono`} disabled={!device.privacy_protocol} placeholder={device.privacy_password_configured ? "Stored — enter to replace" : "Required when privacy is enabled"} type="password" value={device.privacy_password} onChange={(event) => set("privacy_password", event.target.value)} /></label></div></div>}
    <section className="grid min-w-0 gap-3"><div className="flex items-center justify-between gap-3"><div><b className="block text-[10px]">Capabilities</b><small className="text-[8px] text-[var(--text-muted)]">Map OIDs into protocol-independent home state.</small></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold" onClick={() => set("capabilities", [...device.capabilities, newSnmpCapability()])} type="button"><Plus className="size-3.5" />Add capability</button></div>{device.capabilities.map((capability, capabilityIndex) => <SnmpCapabilityEditor capability={capability} deviceIndex={index} index={capabilityIndex} key={`${device.id}-${capabilityIndex}`} onChange={(value) => updateCapability(capabilityIndex, value)} onRemove={() => set("capabilities", device.capabilities.filter((_, currentIndex) => currentIndex !== capabilityIndex))} />)}</section>
    <section className="grid min-w-0 gap-3"><div className="flex items-center justify-between gap-3"><div><b className="block text-[10px]">Presence tracking</b><small className="text-[8px] text-[var(--text-muted)]">Walk a router or access point MAC table locally.</small></div><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold" onClick={() => set("trackers", [...device.trackers, newSnmpTracker(device.trackers.length + 1)])} type="button"><Plus className="size-3.5" />Add target</button></div>{device.trackers.map((tracker, trackerIndex) => <SnmpTrackerEditor deviceIndex={index} index={trackerIndex} key={`${device.id}-tracker-${trackerIndex}`} onChange={(value) => updateTracker(trackerIndex, value)} onRemove={() => set("trackers", device.trackers.filter((_, currentIndex) => currentIndex !== trackerIndex))} tracker={tracker} />)}</section>
  </article>;
}

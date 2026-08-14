import { Activity, Cpu, HardDrive, MemoryStick, ServerCog } from "lucide-react";
import type { AppData } from "../appTypes";
import type { CapabilityKind, Device, Health } from "../types";
import SectionTitle from "./SectionTitle";
import SettingRow from "./SettingRow";

function value(device: Device | undefined, kind: CapabilityKind) {
  const output = device?.capabilities.find((capability) => capability.kind === kind)?.value;
  return typeof output === "number" ? output : undefined;
}

function percent(output?: number) {
  return output == null ? "Waiting for a host sample…" : `${output.toFixed(1)}%`;
}

function duration(seconds?: number) {
  if (seconds == null) return "Waiting for a host sample…";
  const days = Math.floor(seconds / 86_400);
  const hours = Math.floor((seconds % 86_400) / 3_600);
  const minutes = Math.floor((seconds % 3_600) / 60);
  return days ? `${days}d ${hours}h` : hours ? `${hours}h ${minutes}m` : `${minutes}m`;
}

export default function RuntimeHealthPanel({ connected, data, health }: { connected: boolean; data: AppData; health?: Health }) {
  const devices = data.home.rooms.flatMap((room) => room.devices);
  const host = [...data.home.services, ...devices].find((device) => device.metadata.integration === "system_monitor");
  const cpu = value(host, "cpu_usage");
  const memory = value(host, "memory_usage");
  const disk = value(host, "disk_usage");
  const load = value(host, "load_average");
  const hostUptime = value(host, "uptime");

  return <>
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px] col-span-full">
      <SectionTitle title="Host machine" />
      <p className="setting-description [margin:-4px_0_16px] [color:var(--text-muted)] [font-size:11px] [[data-theme=dark]_&]:[color:var(--text-muted)]">Resource use on the machine running Haven, refreshed by the local System Monitor integration.</p>
      <div className="mt-3 grid grid-cols-5 gap-2 max-lg:grid-cols-3 max-sm:grid-cols-2">
        <Stat icon={Cpu} label="CPU" value={percent(cpu)} warning={cpu != null && cpu >= 85} />
        <Stat icon={MemoryStick} label="Memory" value={percent(memory)} warning={memory != null && memory >= 85} />
        <Stat icon={HardDrive} label="Disk" value={percent(disk)} warning={disk != null && disk >= 85} />
        <Stat icon={Activity} label="1 min load" value={load == null ? "Waiting…" : load.toFixed(2)} />
        <Stat icon={ServerCog} label="Host uptime" value={duration(hostUptime)} />
      </div>
      {!host && <p className="m-0 mt-3 text-[10px] text-[var(--warning)]">Enable System Monitor in the local configuration to collect CPU, memory, disk, load, and host uptime.</p>}
    </section>

    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
      <SectionTitle title="Haven engine" />
      <SettingRow label="Service uptime" value={duration(health?.uptime_seconds)} />
      <SettingRow label="Database" value={health?.database ?? "Checking…"} good={health?.database === "connected"} />
      <SettingRow label="Realtime state stream" value={connected ? "Connected" : "Reconnecting"} good={connected} />
      <SettingRow label="Integration runtime" value={`${Object.values(health?.integrations ?? {}).filter((status) => status === "connected" || status === "ready").length} ready`} />
    </section>

    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
      <SectionTitle title="Loaded model" />
      <SettingRow label="Rooms" value={String(data.home.rooms.length)} />
      <SettingRow label="Room devices" value={String(devices.length)} />
      <SettingRow label="Home services" value={String(data.home.services.length)} />
      <SettingRow label="Automations" value={String(data.automations.length)} />
      <SettingRow label="Scenes" value={String(data.scenes.length)} />
    </section>
  </>;
}

function Stat({ icon: Icon, label, value: output, warning = false }: { icon: typeof Cpu; label: string; value: string; warning?: boolean }) {
  return <div className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3"><Icon className={`size-4 ${warning ? "text-[var(--warning)]" : "text-[var(--accent)]"}`} /><b className={`mt-3 block text-sm ${warning ? "text-[var(--warning)]" : ""}`}>{output}</b><small className="mt-0.5 block text-[8px] text-[var(--text-muted)]">{label}</small></div>;
}

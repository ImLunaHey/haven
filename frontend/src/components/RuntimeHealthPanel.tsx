import { Activity, Cpu, HardDrive, MemoryStick, ServerCog } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import type { AppData } from "../appTypes";
import { openHavenDialog } from "../dialogs";
import type { Capability, CapabilityKind, Device, Health } from "../types";
import RuntimeMetricDialog from "./RuntimeMetricDialog";
import SectionTitle from "./SectionTitle";
import SettingRow from "./SettingRow";

const HAVEN_CPU_USAGE = "Haven process CPU usage";
const HAVEN_MEMORY_USAGE = "Haven process memory usage";
const HAVEN_RESIDENT_MEMORY = "Haven resident memory";
const HAVEN_PROCESS_UPTIME = "Haven process uptime";
const HOST_MEMORY_USED = "Host memory used";
const HOST_MEMORY_TOTAL = "Host memory total";

function metric(device: Device | undefined, kind: CapabilityKind, name?: string) {
  return device?.capabilities.find((capability) => capability.kind === kind && (name ? capability.name === name : !capability.name.startsWith("Haven ")));
}

function value(capability?: Capability) {
  return typeof capability?.value === "number" ? capability.value : undefined;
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

function memoryAmount(capability?: Capability) {
  const mebibytes = value(capability);
  if (mebibytes == null) return "Waiting…";
  if (mebibytes >= 1_024) return `${(mebibytes / 1_024).toFixed(1)} GiB`;
  return `${mebibytes.toFixed(1)} MiB`;
}

export default function RuntimeHealthPanel({ connected, data, health }: { connected: boolean; data: AppData; health?: Health }) {
  const dialogs = useManager();
  const devices = data.home.rooms.flatMap((room) => room.devices);
  const host = [...data.home.services, ...devices].find((device) => device.metadata.integration === "system_monitor");
  const cpu = metric(host, "cpu_usage");
  const memory = metric(host, "memory_usage");
  const disk = metric(host, "disk_usage");
  const load = metric(host, "load_average");
  const hostUptime = metric(host, "uptime");
  const hostMemoryUsed = metric(host, "data_size", HOST_MEMORY_USED);
  const hostMemoryTotal = metric(host, "data_size", HOST_MEMORY_TOTAL);
  const processCpu = metric(host, "cpu_usage", HAVEN_CPU_USAGE);
  const processMemory = metric(host, "memory_usage", HAVEN_MEMORY_USAGE);
  const processResidentMemory = metric(host, "data_size", HAVEN_RESIDENT_MEMORY);
  const processUptime = metric(host, "uptime", HAVEN_PROCESS_UPTIME);
  const openMetric = (capability: Capability | undefined, title: string) => {
    if (!capability) return;
    openHavenDialog(dialogs, {
      id: `runtime-metric-${capability.id}`,
      ariaLabel: `${title} history`,
      size: "xl",
      render: (close) => <RuntimeMetricDialog capability={capability} onClose={close} title={title} />,
    });
  };
  const historyAction = (capability: Capability | undefined, title: string) => capability
    ? () => openMetric(capability, title)
    : undefined;

  return <>
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px] col-span-full">
      <SectionTitle title="Host machine" />
      <p className="setting-description [margin:-4px_0_16px] [color:var(--text-muted)] [font-size:11px] [[data-theme=dark]_&]:[color:var(--text-muted)]">Resource use on the machine running Haven, refreshed by the local System Monitor integration.</p>
      <div className="mt-3 grid grid-cols-5 gap-2 max-lg:grid-cols-3 max-sm:grid-cols-2">
        <Stat context="Host" icon={Cpu} label="CPU" onOpen={historyAction(cpu, "Host CPU usage")} value={percent(value(cpu))} warning={(value(cpu) ?? 0) >= 85} />
        <Stat context="Host" detail={`${memoryAmount(hostMemoryUsed)} of ${memoryAmount(hostMemoryTotal)}`} icon={MemoryStick} label="Memory" onOpen={historyAction(memory, "Host memory usage")} value={percent(value(memory))} warning={(value(memory) ?? 0) >= 85} />
        <Stat context="Host" detail="Configured volume" icon={HardDrive} label="Disk" onOpen={historyAction(disk, "Host disk usage")} value={percent(value(disk))} warning={(value(disk) ?? 0) >= 85} />
        <Stat context="Host" detail="Whole machine" icon={Activity} label="1 min load" onOpen={historyAction(load, "Host 1 minute load")} value={value(load) == null ? "Waiting…" : value(load)?.toFixed(2) ?? "Waiting…"} />
        <Stat context="Host" detail="Since last boot" icon={ServerCog} label="Uptime" onOpen={historyAction(hostUptime, "Host uptime")} value={duration(value(hostUptime))} />
      </div>
      {!host && <p className="m-0 mt-3 text-[10px] text-[var(--warning)]">Enable System Monitor in the local configuration to collect CPU, memory, disk, load, and host uptime.</p>}
    </section>

    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px] col-span-full">
      <SectionTitle title="Haven engine" />
      <p className="setting-description [margin:-4px_0_16px] [color:var(--text-muted)] [font-size:11px] [[data-theme=dark]_&]:[color:var(--text-muted)]">Resources used by this Haven process, separate from the rest of the host.</p>
      <div className="mb-4 grid grid-cols-3 gap-2 max-sm:grid-cols-1">
        <Stat context="Haven process" detail="Share of total CPU" icon={Cpu} label="CPU" onOpen={historyAction(processCpu, "Haven process CPU usage")} value={percent(value(processCpu))} warning={(value(processCpu) ?? 0) >= 85} />
        <Stat context="Haven process" detail={`${percent(value(processMemory))} of host RAM`} icon={MemoryStick} label="Resident memory" onOpen={historyAction(processResidentMemory, "Haven resident memory")} value={memoryAmount(processResidentMemory)} warning={(value(processMemory) ?? 0) >= 85} />
        <Stat context="Haven process" detail="Since this service started" icon={ServerCog} label="Uptime" onOpen={historyAction(processUptime, "Haven process uptime")} value={duration(value(processUptime) ?? health?.uptime_seconds)} />
      </div>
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

function Stat({ context, detail, icon: Icon, label, onOpen, value: output, warning = false }: { context: string; detail?: string; icon: typeof Cpu; label: string; onOpen?: () => void; value: string; warning?: boolean }) {
  const content = <><Icon className={`size-4 ${warning ? "text-[var(--warning)]" : "text-[var(--accent)]"}`} /><b className={`mt-3 block text-sm ${warning ? "text-[var(--warning)]" : ""}`}>{output}</b><small className="mt-0.5 block text-[8px] text-[var(--text-muted)]">{label}</small>{detail && <small className="mt-1 block truncate text-[8px] text-[var(--text-muted)]">{detail}</small>}</>;
  if (!onOpen) return <div className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3">{content}</div>;
  return <button aria-label={`Open ${context} ${label} history: ${output}`} className="min-w-0 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3 text-left transition hover:border-[var(--text-muted)] hover:bg-[var(--surface)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]" onClick={onOpen} type="button">{content}</button>;
}

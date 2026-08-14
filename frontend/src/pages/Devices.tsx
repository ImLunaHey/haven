import { Gauge, Power, Search, Settings2, ShieldCheck, Unplug, Wifi } from "lucide-react";
import { useMemo, useState } from "react";
import { Link } from "react-router-dom";
import { useManager } from "@lucid-softworks/dialog-manager";
import type { AppData } from "../appTypes";
import DeviceDetailModal from "../components/DeviceDetailModal";
import DeviceRow from "../components/DeviceRow";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
import { deviceAllowsRegularControl } from "../domain";
import { openHavenDialog } from "../dialogs";

type DeviceFilter = "all" | "controls" | "sensors" | "energy" | "unavailable";

const energyKinds = new Set(["power", "energy", "voltage", "current", "frequency", "power_factor", "apparent_power", "reactive_power"]);
const passiveKinds = new Set(["connectivity", "signal_strength", "battery", "firmware"]);

export default function Devices({ data }: { data: AppData }) {
  const dialogs = useManager();
  const [search, setSearch] = useState("");
  const [roomId, setRoomId] = useState("all");
  const [filter, setFilter] = useState<DeviceFilter>("all");
  const rooms = useMemo(() => data.home.rooms.map((room) => ({
    ...room,
    devices: room.devices.filter((device) => !(device.metadata.integration === "unifi" && device.metadata.address?.startsWith("unifi-poe:"))),
  })), [data.home.rooms]);
  const devices = rooms.flatMap((room) => room.devices.map((device) => ({ device, room })));
  const query = search.trim().toLowerCase();
  const visible = devices.filter(({ device, room }) => {
    const writable = deviceAllowsRegularControl(device) && device.capabilities.some((capability) => capability.writable);
    const sensor = device.capabilities.some((capability) => !capability.writable && !passiveKinds.has(capability.kind));
    const energy = device.capabilities.some((capability) => energyKinds.has(capability.kind));
    const matchesFilter = filter === "all"
      || (filter === "controls" && writable)
      || (filter === "sensors" && sensor)
      || (filter === "energy" && energy)
      || (filter === "unavailable" && !device.available);
    const matchesSearch = !query || [device.name, room.name, device.metadata.manufacturer, device.metadata.model, device.metadata.protocol, device.metadata.integration]
      .filter(Boolean)
      .some((value) => value?.toLowerCase().includes(query));
    return (roomId === "all" || room.id === roomId) && matchesFilter && matchesSearch;
  });
  const visibleRooms = rooms.map((room) => ({ ...room, devices: visible.filter((item) => item.room.id === room.id).map((item) => item.device) })).filter((room) => room.devices.length);
  const openDevice = ({ device, room }: (typeof devices)[number]) => {
    openHavenDialog(dialogs, {
      id: `device-${device.id}`,
      ariaLabel: `${device.name} details`,
      size: "xl",
      render: (close) => <DeviceDetailModal device={device} locationName={room.name} automations={data.automations} scenes={data.scenes} onClose={close} />,
    });
  };
  const online = devices.filter(({ device }) => device.available).length;
  const controllable = devices.filter(({ device }) => deviceAllowsRegularControl(device) && device.capabilities.some((capability) => capability.writable)).length;
  const metered = devices.filter(({ device }) => device.capabilities.some((capability) => energyKinds.has(capability.kind))).length;

  return <Page title="Devices" sub="Everything Haven can observe or control">
    <section className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-lg:grid-cols-2 max-sm:grid-cols-1">
      {[[Unplug, "Devices", String(devices.length)], [Wifi, "Available", `${online}/${devices.length}`], [Power, "Controllable", String(controllable)], [Gauge, "Energy metered", String(metered)]].map(([Icon, label, value]) => { const MetricIcon = Icon as typeof Unplug; return <div className="flex min-w-0 items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-lg:[&:nth-child(2)]:border-r-0 max-lg:[&:nth-child(-n+2)]:border-b max-sm:border-r-0 max-sm:border-b max-sm:last:border-b-0" key={String(label)}><span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><MetricIcon className="size-4" /></span><span className="min-w-0"><strong className="block truncate text-sm">{String(value)}</strong><small className="block text-[10px] text-[var(--text-muted)]">{String(label)}</small></span></div>; })}
    </section>

    <div className="mt-5 flex items-center justify-between gap-3 max-md:items-stretch max-sm:flex-col">
      <div className="flex min-w-0 flex-1 items-center gap-2 max-md:flex-wrap">
        <label className="flex h-10 min-w-64 flex-1 items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[var(--text-muted)] max-sm:min-w-0"><Search className="size-4" /><input aria-label="Search devices" className="min-w-0 flex-1 border-0 bg-transparent text-xs text-[var(--text)] outline-none placeholder:text-[var(--text-muted)]" onChange={(event) => setSearch(event.target.value)} placeholder="Search devices, rooms, or models" value={search} /></label>
        <label className="flex h-10 items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[var(--text-muted)]"><Settings2 className="size-4" /><span className="sr-only">Room</span><select aria-label="Device room" className="border-0 bg-transparent text-xs text-[var(--text)] outline-none" onChange={(event) => setRoomId(event.target.value)} value={roomId}><option value="all">Every room</option>{rooms.filter((room) => room.devices.length).map((room) => <option key={room.id} value={room.id}>{room.name}</option>)}</select></label>
      </div>
      <div className="flex shrink-0 gap-2"><Link className="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] font-medium text-[var(--text)] no-underline" to="/certifications"><ShieldCheck className="size-3.5 text-[var(--accent)]" />Acceptance</Link><Link className="inline-flex min-h-10 items-center justify-center gap-2 rounded-lg bg-[var(--accent)] px-3 text-[10px] font-semibold text-white no-underline" to="/settings"><Unplug className="size-3.5" />Connect devices</Link></div>
    </div>

    <div aria-label="Device type filter" className="mt-3 flex gap-1 overflow-x-auto rounded-lg bg-[var(--surface-muted)] p-1" role="group">
      {(["all", "controls", "sensors", "energy", "unavailable"] as const).map((value) => <button aria-pressed={filter === value} className={`min-h-8 shrink-0 rounded-md px-3 text-[9px] font-semibold capitalize ${filter === value ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "bg-transparent text-[var(--text-muted)]"}`} key={value} onClick={() => setFilter(value)} type="button">{value}</button>)}
    </div>

    {visibleRooms.length ? <div className="mt-5 grid grid-cols-2 gap-4 max-[760px]:grid-cols-1">
      {visibleRooms.map((room) => <section className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm" key={room.id}><SectionTitle title={room.name} /><div className="grid gap-1">{room.devices.map((device) => <DeviceRow device={device} key={device.id} onOpen={() => openDevice({ device, room })} />)}</div></section>)}
    </div> : <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><Search /><h2>No devices match this view</h2><p>Try another room, type, or search term.</p></div>}

  </Page>;
}

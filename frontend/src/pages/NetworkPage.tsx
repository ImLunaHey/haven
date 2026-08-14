import { ArrowDownUp, CheckCircle2, LayoutDashboard, Network, RadioTower, Router, Search, Users, WifiOff, Zap } from "lucide-react";
import { useMemo, useState } from "react";
import { useManager } from "@lucid-softworks/dialog-manager";
import NetworkClientModal from "../components/NetworkClientModal";
import NetworkClientTable from "../components/NetworkClientTable";
import NetworkDeviceCard from "../components/NetworkDeviceCard";
import NetworkDeviceModal from "../components/NetworkDeviceModal";
import Page from "../components/Page";
import ThreadNetworkPanel from "../components/ThreadNetworkPanel";
import UpnpGatewayPanel from "../components/UpnpGatewayPanel";
import { formatDataRate } from "../network";
import { useNetworkQuery } from "../queries/useNetworkQuery";
import { openHavenDialog } from "../dialogs";
import type { NetworkClient, NetworkInfrastructure, NetworkPort } from "../types";

type ConnectionFilter = "all" | "wired" | "wireless";
type NetworkView = "overview" | "infrastructure" | "mesh" | "clients";

export default function NetworkPage() {
  const network = useNetworkQuery();
  const [view, setView] = useState<NetworkView>("overview");
  const [filter, setFilter] = useState<ConnectionFilter>("all");
  const [search, setSearch] = useState("");
  const dialogs = useManager();
  const clients = useMemo(() => {
    const query = search.trim().toLowerCase();
    return (network.data?.clients ?? []).filter((client) => (filter === "all" || client.connection === filter) && (!query || [client.name, client.vendor, client.ip_address, client.connected_to].filter(Boolean).some((value) => value?.toLowerCase().includes(query))));
  }, [filter, network.data?.clients, search]);

  if (network.isPending || network.data?.status === "starting") return <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s]" aria-label="Loading network"><span /><span /><span /></div>;
  if (network.isError) return <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)]"><Network /><h2>Network data is unavailable</h2><p>Haven will reconnect to your local network controller automatically.</p></div>;

  const overview = network.data;
  const online = overview.devices.filter((device) => device.online).length;
  const offline = overview.devices.filter((device) => !device.online);
  const live = overview.status === "connected";
  const metrics = [
    { icon: Network, label: "Infrastructure", value: `${online}/${overview.devices.length} online` },
    { icon: Users, label: "Connected clients", value: String(overview.clients.length) },
    { icon: Zap, label: "PoE output", value: live ? `${overview.total_poe_power_w.toFixed(1)} W` : "—" },
    { icon: ArrowDownUp, label: "Live traffic", value: live ? formatDataRate(overview.download_bps + overview.upload_bps) : "—" },
  ];
  const openClient = (client: NetworkClient) => {
    openHavenDialog(dialogs, {
      id: `network-client-${client.id}`,
      ariaLabel: `${client.name} network details`,
      size: "sm",
      render: (close) => <NetworkClientModal client={client} onClose={close} />,
    });
  };
  const openDevice = (device: NetworkInfrastructure, port: NetworkPort | null = null) => {
    const deviceClients = device.kind === "gateway" ? overview.clients : overview.clients.filter((client) => client.connected_to_id === device.id);
    openHavenDialog(dialogs, {
      id: `network-device-${device.id}`,
      ariaLabel: `${device.name} network details`,
      size: "lg",
      render: (close) => <NetworkDeviceModal device={device} initialSelectedPort={port} clients={deviceClients} onSelectClient={openClient} onClose={close} />,
    });
  };

  return <Page title="Network" sub="Live infrastructure, clients and local mesh health">
    <section className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-lg:grid-cols-2 max-sm:grid-cols-1">
      {metrics.map(({ icon: Icon, label, value }) => <div className="flex min-w-0 items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-lg:[&:nth-child(2)]:border-r-0 max-lg:[&:nth-child(-n+2)]:border-b max-sm:border-r-0 max-sm:border-b max-sm:last:border-b-0" key={label}><span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><Icon className="size-4" /></span><div className="min-w-0"><strong className="block truncate text-sm text-[var(--text)]">{value}</strong><small className="text-[11px] text-[var(--text-muted)]">{label}</small></div></div>)}
    </section>

    <nav aria-label="Network sections" className="mt-5 grid grid-cols-4 rounded-lg bg-[var(--surface-muted)] p-1 max-sm:grid-cols-2">
      {([["overview", LayoutDashboard, "Overview"], ["infrastructure", Router, "Infrastructure"], ["mesh", RadioTower, "Local mesh"], ["clients", Users, "Clients"]] as const).map(([id, Icon, label]) => <button aria-current={view === id ? "page" : undefined} className={`inline-flex min-h-10 items-center justify-center gap-2 rounded-md px-3 text-[10px] font-semibold ${view === id ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "bg-transparent text-[var(--text-muted)]"}`} key={id} onClick={() => setView(id)} type="button"><Icon className="size-3.5" />{label}</button>)}
    </nav>

    {view === "overview" && <div className="mt-5 grid gap-4">
      {!live && <section className="flex items-start gap-3 rounded-lg border border-[color-mix(in_srgb,var(--warning)_35%,var(--separator))] bg-[color-mix(in_srgb,var(--warning)_7%,var(--surface))] p-4"><WifiOff className="mt-0.5 size-5 shrink-0 text-[var(--warning)]" /><div><h2 className="m-0 text-sm font-semibold">Live network readings are unavailable</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Haven is preserving the interruption as missing history while it reconnects.</p></div></section>}
      <section className={`flex items-start gap-3 rounded-lg border p-4 ${offline.length ? "border-[color-mix(in_srgb,var(--warning)_35%,var(--separator))] bg-[color-mix(in_srgb,var(--warning)_7%,var(--surface))]" : "border-[var(--separator)] bg-[var(--surface)]"}`}>
        {offline.length ? <WifiOff className="mt-0.5 size-5 shrink-0 text-[var(--warning)]" /> : <CheckCircle2 className="mt-0.5 size-5 shrink-0 text-[var(--success)]" />}
        <div><h2 className="m-0 text-sm font-semibold">{offline.length ? `${offline.length} network device${offline.length === 1 ? "" : "s"} need attention` : "Network infrastructure is settled"}</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">{offline.length ? offline.map((device) => device.name).join(" · ") : "Every gateway, switch, and access point is reporting normally."}</p></div>
      </section>
      <section className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)]"><header className="border-b border-[var(--separator)] p-4"><h2 className="m-0 text-sm font-semibold">Infrastructure at a glance</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Open a device for ports, clients, traffic, and PoE detail.</p></header><div>{overview.devices.map((device) => <button aria-label={`Open ${device.name} details`} className="flex min-h-14 w-full items-center gap-3 border-0 border-b border-[var(--separator)] bg-transparent px-4 text-left last:border-b-0 hover:bg-[var(--surface-muted)]" key={device.id} onClick={() => openDevice(device)} type="button"><span className={`size-2 shrink-0 rounded-full ${device.online ? "bg-emerald-500" : "bg-amber-500"}`} /><span className="min-w-0 flex-1"><b className="block truncate text-[11px]">{device.name}</b><small className="mt-0.5 block truncate text-[9px] text-[var(--text-muted)]">{device.model} · {device.client_count} clients</small></span><span className="shrink-0 text-right"><b className="block text-[10px]">{device.poe_power_w.toFixed(1)} W PoE</b><small className="text-[8px] text-[var(--text-muted)]">{formatDataRate(device.download_bps + device.upload_bps)}</small></span></button>)}</div></section>
    </div>}

    {view === "infrastructure" && <><div className="mb-3 mt-6 flex items-end justify-between gap-4"><div><h2 className="text-sm font-semibold text-[var(--text)]">Infrastructure</h2><p className="mt-1 text-xs text-[var(--text-muted)]">Gateways, switching, wireless, and internet exposure</p></div><span className="inline-flex items-center gap-1.5 text-xs text-[var(--text-muted)]"><i className="size-1.5 rounded-full bg-emerald-500" />Live</span></div><section className="grid grid-cols-3 gap-3 max-xl:grid-cols-2 max-md:grid-cols-1">{overview.devices.map((device) => <NetworkDeviceCard device={device} key={device.id} onOpen={() => openDevice(device)} onPortOpen={(port) => openDevice(device, port)} />)}</section><UpnpGatewayPanel /></>}

    {view === "mesh" && <ThreadNetworkPanel />}

    {view === "clients" && <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm"><div className="flex items-center justify-between gap-4 border-b border-[var(--separator)] p-4 max-md:flex-col max-md:items-stretch"><div><h2 className="text-sm font-semibold text-[var(--text)]">Connected clients</h2><p className="mt-1 text-xs text-[var(--text-muted)]">{clients.length} visible now</p></div><div className="flex items-center gap-2 max-sm:flex-col max-sm:items-stretch"><label className="flex h-9 min-w-56 items-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--canvas)] px-3 text-[var(--text-muted)] max-sm:min-w-0"><Search className="size-4" /><input aria-label="Search clients" className="min-w-0 flex-1 border-0 bg-transparent text-sm text-[var(--text)] outline-none placeholder:text-[var(--text-muted)]" onChange={(event) => setSearch(event.target.value)} placeholder="Search clients" value={search} /></label><div aria-label="Client connection filter" className="flex rounded-md bg-[var(--surface-muted)] p-1" role="group">{(["all", "wired", "wireless"] as const).map((value) => <button aria-pressed={filter === value} className={`h-7 flex-1 rounded px-3 text-xs font-medium capitalize transition ${filter === value ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "text-[var(--text-muted)] hover:text-[var(--text)]"}`} key={value} onClick={() => setFilter(value)} type="button">{value}</button>)}</div></div></div><NetworkClientTable clients={clients} onSelect={openClient} /></section>}
  </Page>;
}

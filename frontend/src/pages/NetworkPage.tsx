import { ArrowDownUp, Network, Search, Users, Zap } from "lucide-react";
import { useMemo, useState } from "react";
import NetworkClientModal from "../components/NetworkClientModal";
import NetworkClientTable from "../components/NetworkClientTable";
import NetworkDeviceCard from "../components/NetworkDeviceCard";
import NetworkDeviceModal from "../components/NetworkDeviceModal";
import UpnpGatewayPanel from "../components/UpnpGatewayPanel";
import ThreadNetworkPanel from "../components/ThreadNetworkPanel";
import Page from "../components/Page";
import { formatDataRate } from "../network";
import { useNetworkQuery } from "../queries/useNetworkQuery";

type ConnectionFilter = "all" | "wired" | "wireless";

export default function NetworkPage() {
  const network = useNetworkQuery();
  const [filter, setFilter] = useState<ConnectionFilter>("all");
  const [search, setSearch] = useState("");
  const [selectedDeviceId, setSelectedDeviceId] = useState<string | null>(null);
  const [selectedPortIndex, setSelectedPortIndex] = useState<number | null>(null);
  const [selectedClientId, setSelectedClientId] = useState<string | null>(null);
  const clients = useMemo(() => {
    const query = search.trim().toLowerCase();
    return (network.data?.clients ?? []).filter(
      (client) =>
        (filter === "all" || client.connection === filter) &&
        (!query ||
          [client.name, client.vendor, client.ip_address, client.connected_to]
            .filter(Boolean)
            .some((value) => value?.toLowerCase().includes(query))),
    );
  }, [filter, network.data?.clients, search]);

  if (network.isPending || network.data?.status === "starting") {
    return <div className="loading" aria-label="Loading network"><span /><span /><span /></div>;
  }
  if (network.isError) {
    return (
      <div className="empty">
        <Network />
        <h2>Network data is unavailable</h2>
        <p>Haven will reconnect to your UniFi controller automatically.</p>
      </div>
    );
  }

  const overview = network.data;
  const selectedDevice = overview.devices.find(
    (device) => device.id === selectedDeviceId,
  ) ?? null;
  const selectedPort = selectedDevice?.ports.find(
    (port) => port.index === selectedPortIndex,
  ) ?? null;
  const selectedClient = overview.clients.find(
    (client) => client.id === selectedClientId,
  ) ?? null;
  const online = overview.devices.filter((device) => device.online).length;
  const metrics = [
    { icon: Network, label: "Infrastructure", value: `${online}/${overview.devices.length} online` },
    { icon: Users, label: "Connected clients", value: String(overview.clients.length) },
    { icon: Zap, label: "PoE output", value: `${overview.total_poe_power_w.toFixed(1)} W` },
    { icon: ArrowDownUp, label: "Live traffic", value: formatDataRate(overview.download_bps + overview.upload_bps) },
  ];

  return (
    <Page title="Network" sub="Live infrastructure, clients and PoE from your local controller">
      <section className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-lg:grid-cols-2 max-sm:grid-cols-1">
        {metrics.map(({ icon: Icon, label, value }) => (
          <div className="flex min-w-0 items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-lg:[&:nth-child(2)]:border-r-0 max-sm:border-r-0 max-sm:border-b max-sm:last:border-b-0" key={label}>
            <span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]">
              <Icon className="size-4" />
            </span>
            <div className="min-w-0">
              <strong className="block truncate text-sm text-[var(--text)]">{value}</strong>
              <small className="text-[11px] text-[var(--text-muted)]">{label}</small>
            </div>
          </div>
        ))}
      </section>

      <div className="mb-3 mt-6 flex items-end justify-between gap-4">
        <div>
          <h2 className="text-sm font-semibold text-[var(--text)]">Infrastructure</h2>
          <p className="mt-1 text-xs text-[var(--text-muted)]">Gateway, switching and wireless</p>
        </div>
        <span className="inline-flex items-center gap-1.5 text-xs text-[var(--text-muted)]">
          <i className="size-1.5 rounded-full bg-emerald-500" /> Live
        </span>
      </div>
      <section className="grid grid-cols-3 gap-3 max-xl:grid-cols-2 max-md:grid-cols-1">
        {overview.devices.map((device) => (
          <NetworkDeviceCard
            key={device.id}
            device={device}
            onOpen={() => {
              setSelectedDeviceId(device.id);
              setSelectedPortIndex(null);
            }}
            onPortOpen={(port) => {
              setSelectedDeviceId(device.id);
              setSelectedPortIndex(port.index);
            }}
          />
        ))}
      </section>

      <UpnpGatewayPanel />
      <ThreadNetworkPanel />

      <section className="mt-6 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
        <div className="flex items-center justify-between gap-4 border-b border-[var(--separator)] p-4 max-md:flex-col max-md:items-stretch">
          <div>
            <h2 className="text-sm font-semibold text-[var(--text)]">Connected clients</h2>
            <p className="mt-1 text-xs text-[var(--text-muted)]">{clients.length} visible now</p>
          </div>
          <div className="flex items-center gap-2 max-sm:flex-col max-sm:items-stretch">
            <label className="flex h-9 min-w-56 items-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--canvas)] px-3 text-[var(--text-muted)] max-sm:min-w-0">
              <Search className="size-4" />
              <input
                className="min-w-0 flex-1 border-0 bg-transparent text-sm text-[var(--text)] outline-none placeholder:text-[var(--text-muted)]"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                placeholder="Search clients"
                aria-label="Search clients"
              />
            </label>
            <div className="flex rounded-md bg-[var(--surface-muted)] p-1" aria-label="Client connection filter">
              {(["all", "wired", "wireless"] as const).map((value) => (
                <button
                  type="button"
                  key={value}
                  onClick={() => setFilter(value)}
                  aria-pressed={filter === value}
                  className={`h-7 flex-1 rounded px-3 text-xs font-medium capitalize transition ${filter === value ? "bg-[var(--surface)] text-[var(--text)] shadow-sm" : "text-[var(--text-muted)] hover:text-[var(--text)]"}`}
                >
                  {value}
                </button>
              ))}
            </div>
          </div>
        </div>
        <NetworkClientTable clients={clients} onSelect={(client) => setSelectedClientId(client.id)} />
      </section>
      {selectedDevice && !selectedClient && (
        <NetworkDeviceModal
          device={selectedDevice}
          selectedPort={selectedPort}
          clients={
            selectedDevice.kind === "gateway"
              ? overview.clients
              : overview.clients.filter(
                  (client) => client.connected_to_id === selectedDevice.id,
                )
          }
          onSelectPort={(port) => setSelectedPortIndex(port?.index ?? null)}
          onSelectClient={(client) => setSelectedClientId(client.id)}
          onClose={() => {
            setSelectedDeviceId(null);
            setSelectedPortIndex(null);
          }}
        />
      )}
      {selectedClient && (
        <NetworkClientModal client={selectedClient} onClose={() => setSelectedClientId(null)} />
      )}
    </Page>
  );
}

import { Activity, CloudCog, Search, Wifi, WifiOff } from "lucide-react";
import { useMemo, useState } from "react";
import { useManager } from "@lucid-softworks/dialog-manager";
import type { AppData } from "../appTypes";
import DeviceDetailModal from "../components/DeviceDetailModal";
import DeviceRow from "../components/DeviceRow";
import Page from "../components/Page";
import { openHavenDialog } from "../dialogs";

export default function ServicesPage({ data }: { data: AppData }) {
  const dialogs = useManager();
  const [search, setSearch] = useState("");
  const query = search.trim().toLowerCase();
  const services = useMemo(
    () => data.home.services.filter((service) => !query || [service.name, service.metadata.integration, service.metadata.protocol, service.metadata.model]
      .filter(Boolean)
      .some((value) => value?.toLowerCase().includes(query))),
    [data.home.services, query],
  );
  const openService = (service: (typeof data.home.services)[number]) => {
    openHavenDialog(dialogs, {
      id: `service-${service.id}`,
      ariaLabel: `${service.name} details`,
      size: "xl",
      render: (close) => <DeviceDetailModal device={service} locationName="Services · whole home" service automations={data.automations} scenes={data.scenes} onClose={close} />,
    });
  };
  const available = data.home.services.filter((service) => service.available).length;
  const readings = data.home.services.reduce((total, service) => total + service.capabilities.length, 0);

  return <Page title="Services" sub="Feeds and monitors that belong to your whole home">
    <section className="grid grid-cols-3 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-sm:grid-cols-1">
      {[[CloudCog, "Connected services", String(data.home.services.length)], [Wifi, "Available", `${available}/${data.home.services.length}`], [Activity, "Live readings", String(readings)]].map(([Icon, label, value]) => { const MetricIcon = Icon as typeof CloudCog; return <div className="flex min-w-0 items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-sm:border-b max-sm:border-r-0 max-sm:last:border-b-0" key={String(label)}><span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><MetricIcon className="size-4" /></span><span className="min-w-0"><strong className="block truncate text-sm">{String(value)}</strong><small className="block text-[10px] text-[var(--text-muted)]">{String(label)}</small></span></div>; })}
    </section>

    <label className="mt-5 flex h-10 items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-[var(--text-muted)]"><Search className="size-4" /><input aria-label="Search services" className="min-w-0 flex-1 border-0 bg-transparent text-xs text-[var(--text)] outline-none placeholder:text-[var(--text-muted)]" onChange={(event) => setSearch(event.target.value)} placeholder="Search services or providers" value={search} /></label>

    {services.length ? <section className="mt-4 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm"><div className="grid gap-1">{services.map((service) => <DeviceRow device={service} key={service.id} onOpen={() => openService(service)} />)}</div></section> : <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6">{data.home.services.length ? <Search /> : <WifiOff />}<h2>{data.home.services.length ? "No services match" : "No services connected"}</h2><p>{data.home.services.length ? "Try another provider or service name." : "Home-wide feeds such as GitHub and earthquake alerts will appear here after setup."}</p></div>}
  </Page>;
}

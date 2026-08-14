import { TrainFront } from "lucide-react";
import { railProviderActivity } from "../railStatusModel";
import type { RailOverview } from "../types";

export default function EuropeanRailStatusPanel({ networks }: { networks: RailOverview[] }) {
  const activeTrains = networks.reduce((count, network) => count + network.vehicles.length, 0);
  return <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)]">
    <div className="flex items-center justify-between gap-3"><div><span className="eyebrow [font-size:9px]! [font-weight:700] [letter-spacing:.8px] [color:var(--text-muted)]! [margin-bottom:7px]!">Europe</span><h2 className="m-0 mt-1 text-base">Live rail</h2></div><TrainFront className="size-5 text-[var(--accent)]" /></div>
    {networks.length ? <>
      <div className="mt-4 rounded-xl bg-[var(--surface-muted)] p-3"><b className="block text-lg">{activeTrains}</b><small className="text-[8px] text-[var(--text-muted)]">active train estimates across Europe</small></div>
      <div className="mt-3 grid gap-2">{networks.map((network) => {
        const activity = railProviderActivity(network);
        return <div className="rounded-xl border border-[var(--separator)] p-3" key={network.provider_id}><div className="flex items-start justify-between gap-3"><div><b className="block text-xs">{network.provider_name}</b><small className="mt-1 block text-[9px] text-[var(--text-muted)]">{activity.detail}</small></div><span className="shrink-0 text-[8px] text-[var(--text-muted)]">{activity.status}</span></div><a className="mt-2 block text-[9px]" href={network.attribution_url} rel="noreferrer" target="_blank">Official data source</a></div>;
      })}</div>
    </> : <p className="mt-4 text-xs text-[var(--text-muted)]">Enable European rail in Settings to add Eurostar and SNCF live estimates.</p>}
    <p className="m-0 mt-4 text-[9px] leading-relaxed text-[var(--text-muted)]">Positions are timetable estimates from official GTFS-Realtime delay feeds, not GPS. A connected provider can show no trains between its last and first services.</p>
  </section>;
}

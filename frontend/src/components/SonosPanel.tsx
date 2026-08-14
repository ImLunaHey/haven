import { RadioTower, ServerOff, Settings2, Speaker } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Link } from "react-router-dom";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import { useSonosFavoritesQuery } from "../queries/useSonosFavoritesQuery";
import { useSonosOverviewQuery } from "../queries/useSonosOverviewQuery";
import SonosAlarms from "./SonosAlarms";
import SonosFavorites from "./SonosFavorites";
import SonosGroupCard from "./SonosGroupCard";

export default function SonosPanel() {
  const overview = useSonosOverviewQuery();
  const favorites = useSonosFavoritesQuery(overview.data?.status !== "disabled");
  const shell = useHomeShellQuery();
  const [selectedGroup, setSelectedGroup] = useState("");
  const devices = useMemo(() => shell.data?.home.rooms.flatMap((room) => room.devices).filter((device) => device.metadata.protocol === "sonos") ?? [], [shell.data]);
  useEffect(() => { if (!overview.data?.groups.some((group) => group.id === selectedGroup)) setSelectedGroup(overview.data?.groups[0]?.id ?? ""); }, [overview.data, selectedGroup]);

  if (overview.isPending) return <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s] min-h-52" aria-label="Loading Sonos system"><span /><span /><span /></div>;
  if (overview.isError) return <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><ServerOff /><h2>Sonos is unavailable</h2><p>Haven will reconnect to the local system automatically.</p></div>;
  if (overview.data.status === "disabled") return <section className="mt-5 rounded-xl border border-dashed border-[var(--separator)] bg-[var(--surface)] p-8 text-center"><Speaker className="mx-auto size-7 text-[var(--text-muted)]" /><h2 className="mb-0 mt-3 text-sm">Native Sonos is off</h2><p className="mx-auto mb-4 mt-1 max-w-md text-[10px] leading-relaxed text-[var(--text-muted)]">Enable direct LAN discovery to use whole-home playback, grouping, sound tuning, queues, favourites, alarms, scenes, and automations.</p><Link className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white no-underline" to="/settings"><Settings2 className="size-3.5" />Open integration settings</Link></section>;
  if (!overview.data.groups.length) return <section className="mt-5 rounded-xl border border-dashed border-[var(--separator)] bg-[var(--surface)] p-8 text-center"><RadioTower className="mx-auto size-7 text-[var(--text-muted)]" /><h2 className="mb-0 mt-3 text-sm">Looking for Sonos rooms</h2><p className="mx-auto mb-0 mt-1 max-w-md text-[10px] leading-relaxed text-[var(--text-muted)]">Keep Haven and your speakers on the same local network. Discovery and reconnection happen automatically.</p></section>;

  return <div className="min-w-0">
    <section className="mt-5 grid min-w-0 grid-cols-3 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] max-sm:grid-cols-1"><div className="min-w-0 border-r border-[var(--separator)] p-4 max-sm:border-b max-sm:border-r-0"><b className="block truncate text-sm">{overview.data.groups.length}</b><small className="text-[9px] text-[var(--text-muted)]">Listening {overview.data.groups.length === 1 ? "group" : "groups"}</small></div><div className="min-w-0 border-r border-[var(--separator)] p-4 max-sm:border-b max-sm:border-r-0"><b className="block truncate text-sm">{overview.data.players.length}</b><small className="text-[9px] text-[var(--text-muted)]">Local players</small></div><div className="min-w-0 p-4"><b className={`block truncate text-sm ${overview.data.status === "connected" ? "text-emerald-500" : "text-amber-500"}`}>{overview.data.status === "connected" ? "All connected" : overview.data.status}</b><small className="text-[9px] text-[var(--text-muted)]">{overview.data.event_subscriptions} live subscriptions · poll recovery</small></div></section>
    {favorites.data && <SonosFavorites favorites={favorites.data} groups={overview.data.groups} onGroupChange={setSelectedGroup} selectedGroupId={selectedGroup} />}
    <section className="mt-5 min-w-0" aria-labelledby="sonos-groups-title"><div className="mb-2"><h2 className="m-0 text-xs font-semibold" id="sonos-groups-title">What is happening at home</h2><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Playback follows rooms and groups, not protocol entities</p></div><div className="grid min-w-0 grid-cols-2 gap-3 max-xl:grid-cols-1">{overview.data.groups.map((group) => <SonosGroupCard devices={devices} group={group} groups={overview.data.groups} key={group.id} players={overview.data.players} />)}</div></section>
    <SonosAlarms alarms={overview.data.alarms} favorites={favorites.data ?? []} players={overview.data.players} />
  </div>;
}

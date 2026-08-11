import { AudioLines, CirclePlay, Library, Monitor, Radio, Search, Server, Speaker, Workflow } from "lucide-react";
import { useState } from "react";
import { Link } from "react-router-dom";
import MediaItemCard from "../components/MediaItemCard";
import MediaAutomationSetup from "../components/MediaAutomationSetup";
import MediaSessionCard from "../components/MediaSessionCard";
import Page from "../components/Page";
import { useMediaLibraryQuery } from "../queries/useMediaLibraryQuery";
import { useMediaQuery } from "../queries/useMediaQuery";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import HomeMediaRendererCard from "../components/HomeMediaRendererCard";
import DlnaLibraryBrowser from "../components/DlnaLibraryBrowser";
import RadioBrowserPanel from "../components/RadioBrowserPanel";
import TtsPanel from "../components/TtsPanel";
import SonosPanel from "../components/SonosPanel";

export default function MediaPage() {
  const media = useMediaQuery();
  const library = useMediaLibraryQuery();
  const shell = useHomeShellQuery();
  const [view, setView] = useState<"players" | "sonos" | "library" | "network" | "radio" | "voice">("players");
  const [search, setSearch] = useState("");
  const sessions = media.data?.sessions ?? [];
  const active = sessions.filter((session) => session.state !== "stopped");
  const renderers = shell.data?.home.rooms.flatMap((room) => room.devices).filter((device) => device.capabilities.some((capability) => capability.kind === "media_state")) ?? [];
  return (
    <Page title="Media" sub="Local playback, libraries, live radio and household announcements">
      <section className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-lg:grid-cols-2">
        {[[Server, "Server", media.isPending ? "Connecting…" : media.data?.server_name ?? "Local media"], [CirclePlay, "Active", `${active.length} playing`], [Monitor, "Players", String(sessions.length + renderers.length)], [Workflow, "Automation", "Playback aware"]].map(([Icon, label, value]) => { const MetricIcon = Icon as typeof Server; return <div key={String(label)} className="flex min-w-0 items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-lg:[&:nth-child(even)]:border-r-0 max-lg:[&:nth-child(-n+2)]:border-b"><span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><MetricIcon className="size-4" /></span><div className="min-w-0"><strong className="block truncate text-sm">{String(value)}</strong><small className="block truncate text-[10px] text-[var(--text-muted)]">{String(label)}</small></div></div>; })}
      </section>
      <div className="mt-6 flex flex-wrap items-center justify-between gap-3"><div className="grid min-w-0 flex-1 grid-cols-6 rounded-md bg-[var(--surface-muted)] p-1 max-sm:grid-cols-3">{[["players", Monitor, "Players"], ["sonos", Speaker, "Sonos"], ["library", Library, "Library"], ["network", Server, "Network"], ["radio", Radio, "Radio"], ["voice", AudioLines, "Voice"]].map(([id, Icon, label]) => { const TabIcon = Icon as typeof Monitor; return <button type="button" key={String(id)} className={`min-w-0 rounded-sm px-1.5 py-2 text-[9px] font-medium sm:px-2 ${view === id ? "bg-[var(--surface)] shadow-sm" : "text-[var(--text-muted)]"}`} onClick={() => setView(id as typeof view)}><TabIcon className="mr-1 inline size-3" /><span className="truncate">{String(label)}</span></button>; })}</div><Link className="shrink-0 text-[10px] font-medium text-[var(--accent)] no-underline" to="/automations">Build automation</Link></div>
      {view === "players" ? <>{renderers.length > 0 && <section className="mt-3"><h2 className="mb-2 text-xs font-semibold">Home renderers</h2><div className="grid grid-cols-2 gap-3 max-lg:grid-cols-1">{renderers.map((device) => <HomeMediaRendererCard device={device} key={device.id} />)}</div></section>}{media.isPending ? <div className="loading" aria-label="Loading media"><span /><span /><span /></div> : media.isError && renderers.length === 0 ? <div className="empty mt-6"><Server /><h2>Jellyfin is unavailable</h2><p>Local players and Sonos remain available while Haven reconnects.</p></div> : sessions.length ? <section className="mt-3 grid grid-cols-2 gap-3 max-lg:grid-cols-1">{sessions.map((session) => <MediaSessionCard key={session.id} session={session} />)}</section> : renderers.length === 0 ? <div className="empty mt-6"><Monitor /><h2>No media players yet</h2><p>Enable a local media integration or start a Jellyfin player.</p></div> : null}<MediaAutomationSetup /></> : view === "sonos" ? <SonosPanel /> : view === "network" ? <DlnaLibraryBrowser /> : view === "radio" ? <RadioBrowserPanel /> : view === "voice" ? <TtsPanel /> : <><label className="mt-3 flex items-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3"><Search className="size-4 text-[var(--text-muted)]" /><input className="min-w-0 flex-1 border-0 bg-transparent px-0 py-3 outline-none" value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search your library" aria-label="Search media library" /></label>{library.isPending ? <div className="loading" aria-label="Loading media library"><span /><span /><span /></div> : library.isError ? <div className="empty mt-6"><Library /><h2>Library unavailable</h2><p>Playback controls will keep working while Haven reconnects.</p></div> : (() => { const items = library.data.filter((item) => `${item.name} ${item.series_name ?? ""}`.toLowerCase().includes(search.trim().toLowerCase())); return items.length ? <section className="mt-3 grid grid-cols-6 gap-3 max-xl:grid-cols-4 max-md:grid-cols-3 max-sm:grid-cols-2">{items.map((item) => <MediaItemCard item={item} sessions={sessions} key={item.id} />)}</section> : <div className="empty mt-6"><Search /><h2>No matching media</h2><p>Try a different title or series name.</p></div>; })()}</>}
    </Page>
  );
}

import { CirclePlay, Monitor, Server, Workflow } from "lucide-react";
import { Link } from "react-router-dom";
import MediaSessionCard from "../components/MediaSessionCard";
import Page from "../components/Page";
import { useMediaQuery } from "../queries/useMediaQuery";

export default function MediaPage() {
  const media = useMediaQuery();
  if (media.isPending) return <div className="loading" aria-label="Loading media"><span /><span /><span /></div>;
  if (media.isError) return <div className="empty"><Server /><h2>Jellyfin is unavailable</h2><p>Haven will reconnect automatically.</p></div>;
  const sessions = media.data.sessions;
  const active = sessions.filter((session) => session.state !== "stopped");
  return (
    <Page title="Media" sub="Playback awareness and automation signals from your local Jellyfin server">
      <section className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-lg:grid-cols-2">
        {[[Server, "Server", media.data.server_name ?? "Jellyfin"], [CirclePlay, "Active", `${active.length} playing`], [Monitor, "Players", String(sessions.length)], [Workflow, "Automation", "Playback aware"]].map(([Icon, label, value]) => { const MetricIcon = Icon as typeof Server; return <div key={String(label)} className="flex min-w-0 items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-lg:[&:nth-child(even)]:border-r-0 max-lg:[&:nth-child(-n+2)]:border-b"><span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><MetricIcon className="size-4" /></span><div className="min-w-0"><strong className="block truncate text-sm">{String(value)}</strong><small className="block truncate text-[10px] text-[var(--text-muted)]">{String(label)}</small></div></div>; })}
      </section>
      <div className="mt-6 flex items-center justify-between"><div><h2 className="m-0 text-sm font-semibold">Players</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Playback changes update instantly and can start scenes or notifications.</p></div><Link className="text-[10px] font-medium text-[var(--accent)] no-underline" to="/automations">Build automation</Link></div>
      {sessions.length ? <section className="mt-3 grid grid-cols-2 gap-3 max-lg:grid-cols-1">{sessions.map((session) => <MediaSessionCard key={session.id} session={session} />)}</section> : <div className="empty mt-6"><Monitor /><h2>No Jellyfin players yet</h2><p>A player will appear here after it connects to the server.</p></div>}
    </Page>
  );
}

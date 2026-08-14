import { ChevronRight, Library, LoaderCircle, Server } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useDlnaBrowseQuery } from "../queries/useDlnaBrowseQuery";
import { useDlnaServersQuery } from "../queries/useDlnaServersQuery";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import { usePlayDlnaResource } from "../queries/usePlayDlnaResource";
import DlnaObjectCard from "./DlnaObjectCard";
import DlnaLibraryFilters from "./DlnaLibraryFilters";
import type { DlnaSortOrder } from "../types";

type Crumb = { id: string; title: string };

export default function DlnaLibraryBrowser() {
  const servers = useDlnaServersQuery();
  const shell = useHomeShellQuery();
  const [serverId, setServerId] = useState("");
  const [path, setPath] = useState<Crumb[]>([{ id: "0", title: "Library" }]);
  const [rendererId, setRendererId] = useState("");
  const [search, setSearch] = useState("");
  const [sort, setSort] = useState<DlnaSortOrder>("default");
  const current = path.at(-1) ?? path[0];
  const browse = useDlnaBrowseQuery(serverId, current.id, search, sort);
  const play = usePlayDlnaResource();
  const renderers = useMemo(() => shell.data?.home.rooms.flatMap((room) => room.devices).filter((device) => (device.metadata.protocol === "upnp" || device.metadata.integration === "upnp") && device.capabilities.some((capability) => capability.kind === "media_state" && capability.writable)) ?? [], [shell.data]);
  useEffect(() => { if (!serverId && servers.data?.[0]) setServerId(servers.data[0].id); }, [serverId, servers.data]);
  useEffect(() => { if (!rendererId && renderers[0]) setRendererId(renderers[0].id); }, [rendererId, renderers]);
  const renderer = renderers.find((device) => device.id === rendererId);
  const selectedServer = servers.data?.find((server) => server.id === serverId);
  const canSearch = selectedServer?.search_capabilities.some((capability) => capability === "*" || ["dc:title", "upnp:artist", "upnp:album"].includes(capability)) ?? false;
  const canSort = selectedServer?.sort_capabilities.some((capability) => capability === "*" || capability === "dc:title") ?? false;

  if (servers.isPending) return <div className="flex min-h-40 items-center justify-center gap-2 text-xs text-[var(--text-muted)]"><LoaderCircle className="size-4 animate-spin" />Searching network libraries…</div>;
  if (servers.isError) return <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><Server /><h2>Network libraries unavailable</h2><p>Haven will retry through the normal query lifecycle.</p></div>;
  if (!servers.data.length) return <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><Library /><h2>No network libraries yet</h2><p>Enable UPnP / IGD in Settings. Compatible DLNA servers appear automatically.</p></div>;
  return <section className="mt-3">
    <div className="grid grid-cols-2 gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Media server<select aria-label="DLNA media server" className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" value={serverId} onChange={(event) => { setServerId(event.target.value); setPath([{ id: "0", title: "Library" }]); setSearch(""); setSort("default"); }}>{servers.data.map((server) => <option key={server.id} value={server.id}>{server.name}</option>)}</select></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Play on<select aria-label="DLNA target renderer" className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" value={rendererId} onChange={(event) => setRendererId(event.target.value)}><option value="">Choose a renderer</option>{renderers.map((device) => <option key={device.id} value={device.id}>{device.name}</option>)}</select></label></div>
    <DlnaLibraryFilters canSearch={canSearch} canSort={canSort} onQueryChange={setSearch} onSortChange={setSort} query={search} sort={sort} />
    <nav aria-label="Network library path" className="mt-3 flex min-w-0 items-center gap-1 overflow-x-auto py-1">{path.map((crumb, index) => <span className="flex shrink-0 items-center gap-1" key={`${crumb.id}-${index}`}>{index > 0 && <ChevronRight className="size-3 text-[var(--text-muted)]" />}<button className={`rounded-md px-2 py-1 text-[9px] ${index === path.length - 1 ? "bg-[var(--surface-muted)] font-semibold" : "text-[var(--accent)]"}`} onClick={() => setPath((currentPath) => currentPath.slice(0, index + 1))} type="button">{crumb.title}</button></span>)}</nav>
    {search && <p className="m-0 mt-2 text-[10px] text-[var(--text-muted)]">Results for “{search}” in {current.title}</p>}
    {browse.isPending ? <div className="flex min-h-40 items-center justify-center gap-2 text-xs text-[var(--text-muted)]"><LoaderCircle className="size-4 animate-spin" />{search ? `Searching ${current.title}…` : `Opening ${current.title}…`}</div> : browse.isError ? <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-4"><Server /><h2>{search ? "Search unavailable" : "This folder is unavailable"}</h2><p>The media server did not complete its ContentDirectory request.</p></div> : browse.data.items.length ? <div className="mt-2 grid grid-cols-4 gap-3 max-xl:grid-cols-3 max-md:grid-cols-2">{browse.data.items.map((item) => <DlnaObjectCard key={item.id} item={item} canPlay={Boolean(renderer)} playing={play.isPending && play.variables?.object_id === item.id} onOpen={() => { setSearch(""); setPath((currentPath) => [...currentPath, { id: item.id, title: item.title }]); }} onPlay={() => { if (renderer && serverId) play.mutate({ server_id: serverId, renderer_id: renderer.id, object_id: item.id }); }} />)}</div> : <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-4"><Library /><h2>{search ? "No matches" : "This folder is empty"}</h2><p>{search ? "Try another title, artist or album." : "The server returned no child objects."}</p></div>}
    {play.isSuccess && <p role="status" className="mt-3 rounded-md bg-[var(--success-soft)] p-3 text-[10px] text-[var(--success)]">Playing {play.data.title} on {renderer?.name ?? "renderer"} · {play.data.mime_type ?? "compatible format"}</p>}
    {play.isError && <p role="alert" className="mt-3 rounded-md bg-[var(--danger-soft)] p-3 text-[10px] text-[var(--danger)]">The renderer could not start this resource.</p>}
  </section>;
}

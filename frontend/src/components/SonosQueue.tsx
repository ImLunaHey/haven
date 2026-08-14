import { ListMusic, Play, Plus, Trash2, X } from "lucide-react";
import { useState } from "react";
import { useAddSonosQueueItem } from "../queries/useAddSonosQueueItem";
import { useSonosGroupCommand } from "../queries/useSonosGroupCommand";
import { useSonosQueueQuery } from "../queries/useSonosQueueQuery";

export default function SonosQueue({ groupId }: { groupId: string }) {
  const queue = useSonosQueueQuery(groupId);
  const command = useSonosGroupCommand();
  const add = useAddSonosQueueItem();
  const [uri, setUri] = useState("");
  const [title, setTitle] = useState("");
  const pending = command.isPending || add.isPending;

  return <section className="mt-3 min-w-0 rounded-xl bg-[var(--surface-muted)] p-3" aria-labelledby={`queue-${groupId}`}>
    <div className="flex min-w-0 items-center justify-between gap-3">
      <div className="min-w-0"><h4 className="m-0 flex items-center gap-1.5 text-[10px] font-semibold" id={`queue-${groupId}`}><ListMusic className="size-3.5" />Queue</h4><p className="m-0 mt-0.5 text-[8px] text-[var(--text-muted)]">{queue.data ? `${queue.data.total_matches} items` : "Loading from the coordinator"}</p></div>
      <button aria-label="Clear Sonos queue" className="grid size-8 shrink-0 place-items-center rounded-lg text-[var(--text-muted)] transition hover:bg-[var(--surface)] hover:text-[var(--danger)] disabled:opacity-40" disabled={pending || !queue.data?.items.length} onClick={() => command.mutate({ groupId, command: { type: "clear_queue" } })} type="button"><Trash2 className="size-3.5" /></button>
    </div>
    {queue.isPending ? <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s] min-h-24" aria-label="Loading Sonos queue"><span /><span /><span /></div> : queue.isError ? <p className="my-4 text-[9px] text-[var(--danger)]" role="alert">The queue could not be loaded.</p> : queue.data.items.length ? <ol className="m-0 mt-3 grid max-h-72 list-none gap-1 overflow-y-auto p-0">{queue.data.items.map((item, index) => <li className="flex min-w-0 items-center gap-2 rounded-lg bg-[var(--surface)] px-2 py-2" key={item.id}><span className="w-5 shrink-0 text-center text-[8px] tabular-nums text-[var(--text-muted)]">{index + 1}</span><span className="min-w-0 flex-1"><b className="block truncate text-[9px]">{item.title}</b><small className="block truncate text-[8px] text-[var(--text-muted)]">{item.artist ?? item.album ?? "Sonos queue"}</small></span><button aria-label={`Play ${item.title}`} className="grid size-7 shrink-0 place-items-center rounded-md text-[var(--text-muted)] hover:bg-[var(--surface-muted)] hover:text-[var(--accent)]" disabled={pending} onClick={() => command.mutate({ groupId, command: { type: "play_queue", index } })} type="button"><Play className="size-3 fill-current" /></button><button aria-label={`Remove ${item.title}`} className="grid size-7 shrink-0 place-items-center rounded-md text-[var(--text-muted)] hover:bg-[var(--surface-muted)] hover:text-[var(--danger)]" disabled={pending} onClick={() => command.mutate({ groupId, command: { type: "remove_queue_item", index } })} type="button"><X className="size-3" /></button></li>)}</ol> : <p className="my-5 text-center text-[9px] text-[var(--text-muted)]">Nothing queued yet.</p>}
    <form className="mt-3 grid min-w-0 grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)_auto] gap-2 max-sm:grid-cols-1" onSubmit={(event) => { event.preventDefault(); const cleanUri = uri.trim(); if (!cleanUri) return; add.mutate({ groupId, input: { uri: cleanUri, title: title.trim() || "Queued audio", position: null, as_next: false } }, { onSuccess: () => { setUri(""); setTitle(""); } }); }}>
      <input aria-label="Queue item title" className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 py-2 text-[9px] outline-none focus:border-[var(--accent)]" onChange={(event) => setTitle(event.target.value)} placeholder="Title" value={title} />
      <input aria-label="Queue media URL" className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 py-2 text-[9px] outline-none focus:border-[var(--accent)]" onChange={(event) => setUri(event.target.value)} placeholder="Local or HTTPS media URL" required type="url" value={uri} />
      <button className="inline-flex min-h-9 items-center justify-center gap-1 rounded-lg bg-[var(--accent)] px-3 text-[9px] font-semibold text-white disabled:opacity-40" disabled={pending || !uri.trim()} type="submit"><Plus className="size-3" />Add</button>
    </form>
    {(command.isError || add.isError) && <p className="mt-2 text-[9px] text-[var(--danger)]" role="alert">The Sonos system rejected that queue change.</p>}
  </section>;
}

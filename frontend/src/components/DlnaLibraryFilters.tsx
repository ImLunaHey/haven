import { Search, X } from "lucide-react";
import { useState } from "react";
import type { DlnaSortOrder } from "../types";

export default function DlnaLibraryFilters({
  canSearch,
  canSort,
  query,
  sort,
  onQueryChange,
  onSortChange,
}: {
  canSearch: boolean;
  canSort: boolean;
  query: string;
  sort: DlnaSortOrder;
  onQueryChange: (query: string) => void;
  onSortChange: (sort: DlnaSortOrder) => void;
}) {
  const [draft, setDraft] = useState(query);
  return <form className="mt-3 flex min-w-0 gap-2 max-sm:flex-col" onSubmit={(event) => { event.preventDefault(); if (draft.trim().length >= 2) onQueryChange(draft.trim()); }}>
    <label className="flex min-h-9 min-w-0 flex-1 items-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[var(--text-muted)]"><Search className="size-3.5 shrink-0" /><input aria-label="Search network library" className="min-w-0 flex-1 border-0 bg-transparent text-xs text-[var(--text)] outline-none placeholder:text-[var(--text-muted)]" disabled={!canSearch} onChange={(event) => setDraft(event.target.value)} placeholder={canSearch ? "Search titles, artists and albums" : "This server does not advertise search"} value={draft} />{query && <button aria-label="Clear library search" className="grid size-6 shrink-0 place-items-center rounded text-[var(--text-muted)]" onClick={() => { setDraft(""); onQueryChange(""); }} type="button"><X className="size-3.5" /></button>}</label>
    <button className="min-h-9 rounded-md bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-40" disabled={!canSearch || draft.trim().length < 2} type="submit">Search</button>
    <select aria-label="Sort network library" className="min-h-9 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] text-[var(--text)] disabled:opacity-50" disabled={!canSort} onChange={(event) => onSortChange(event.target.value as DlnaSortOrder)} value={sort}><option value="default">Server order</option><option value="title_ascending">Title A–Z</option><option value="title_descending">Title Z–A</option></select>
  </form>;
}

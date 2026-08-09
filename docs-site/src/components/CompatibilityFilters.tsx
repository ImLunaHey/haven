import { Search } from "lucide-react";
import { supportLevelLabels, supportLevelOrder } from "../data/supportLevels";
import type { SupportLevel } from "../data/types";

interface CompatibilityFiltersProps {
  query: string;
  level: SupportLevel | "all";
  onQueryChange: (query: string) => void;
  onLevelChange: (level: SupportLevel | "all") => void;
}

export const CompatibilityFilters = ({
  query,
  level,
  onQueryChange,
  onLevelChange,
}: CompatibilityFiltersProps) => (
  <div className="mt-8 grid gap-4 rounded-2xl border border-line bg-surface p-4 sm:p-5">
    <label className="relative block">
      <span className="sr-only">Search integrations</span>
      <Search aria-hidden="true" className="absolute left-3.5 top-1/2 -translate-y-1/2 text-subtle" size={17} />
      <input
        className="h-11 w-full rounded-xl border border-line bg-input pl-10 pr-4 text-sm text-strong outline-none transition placeholder:text-subtle hover:border-line-strong focus:border-accent focus:ring-2 focus:ring-accent/20"
        onChange={(event) => onQueryChange(event.target.value)}
        placeholder="Search by integration, domain or capability"
        type="search"
        value={query}
      />
    </label>
    <div aria-label="Filter by support level" className="flex flex-wrap gap-2" role="group">
      <button
        aria-pressed={level === "all"}
        className={`min-h-9 rounded-lg border px-3 text-xs font-semibold transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent ${
          level === "all" ? "border-line-strong bg-selected text-strong" : "border-line bg-page text-muted hover:text-strong"
        }`}
        onClick={() => onLevelChange("all")}
        type="button"
      >
        All
      </button>
      {supportLevelOrder.map((option) => (
        <button
          aria-pressed={level === option}
          className={`min-h-9 rounded-lg border px-3 text-xs font-semibold transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent ${
            level === option
              ? "border-line-strong bg-selected text-strong"
              : "border-line bg-page text-muted hover:text-strong"
          }`}
          key={option}
          onClick={() => onLevelChange(option)}
          type="button"
        >
          {supportLevelLabels[option]}
        </button>
      ))}
    </div>
  </div>
);

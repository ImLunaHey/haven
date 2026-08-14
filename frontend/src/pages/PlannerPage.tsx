import { useState } from "react";
import { CalendarDays, CloudSun, Sparkles, type LucideIcon } from "lucide-react";
import CalendarPanel from "../components/CalendarPanel";
import ConversationPanel from "../components/ConversationPanel";
import TodoPanel from "../components/TodoPanel";
import WeatherPanel from "../components/WeatherPanel";
import SunPanel from "../components/SunPanel";
import Page from "../components/Page";

type PlannerView = "today" | "conditions" | "assistant";

const views: Array<{
  id: PlannerView;
  label: string;
  description: string;
  icon: LucideIcon;
}> = [
  { id: "today", label: "Today", description: "Events and household tasks", icon: CalendarDays },
  { id: "conditions", label: "Weather & daylight", description: "Forecast and solar timing", icon: CloudSun },
  { id: "assistant", label: "Ask Haven", description: "Use natural language", icon: Sparkles },
];

export default function PlannerPage() {
  const [view, setView] = useState<PlannerView>("today");

  return (
    <Page title="Planner" sub="The small things your home can remember for you">
      <div
        aria-label="Planner views"
        className="mb-4 grid grid-cols-3 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-sm:grid-cols-1"
        role="tablist"
      >
        {views.map(({ id, label, description, icon: Icon }) => (
          <button
            aria-selected={view === id}
            className={`flex items-center gap-3 border-0 border-r border-[var(--separator)] bg-transparent p-3 text-left last:border-r-0 hover:bg-[var(--surface-muted)] max-sm:border-b max-sm:border-r-0 max-sm:last:border-b-0 ${view === id ? "bg-[var(--accent-soft)]! text-[var(--accent)]" : "text-[var(--text)]"}`}
            key={id}
            onClick={() => setView(id)}
            role="tab"
            type="button"
          >
            <span className={`grid size-8 shrink-0 place-items-center rounded-md ${view === id ? "bg-[var(--accent)] text-white" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
              <Icon className="size-3.5" />
            </span>
            <span className="min-w-0">
              <b className="block truncate text-[11px]">{label}</b>
              <small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)] max-md:hidden">{description}</small>
            </span>
          </button>
        ))}
      </div>

      {view === "today" && (
        <div className="planner-today [display:grid] [gap:12px]">
          <CalendarPanel />
          <TodoPanel />
        </div>
      )}
      {view === "conditions" && (
        <div className="planner-context [display:grid] [gap:12px]">
          <WeatherPanel />
          <SunPanel />
        </div>
      )}
      {view === "assistant" && (
        <div className="planner-assistant [max-width:760px]">
          <ConversationPanel />
        </div>
      )}
    </Page>
  );
}

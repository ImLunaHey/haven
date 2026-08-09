import { Clock3, House, Moon, Plane, ShieldCheck } from "lucide-react";
import type { HouseholdContext } from "../types";

const modeDetails = {
  home: { label: "Home", icon: House, tone: "home" },
  away: { label: "Away", icon: ShieldCheck, tone: "away" },
  night: { label: "Night", icon: Moon, tone: "night" },
  holiday: { label: "Holiday", icon: Plane, tone: "holiday" },
} as const;

export default function HouseholdContextCard({
  context,
  loading,
}: {
  context?: HouseholdContext;
  loading: boolean;
}) {
  if (loading || !context)
    return <section className="context-card context-loading">Reading your home…</section>;
  const detail = modeDetails[context.mode];
  const Icon = detail.icon;
  const peopleHome = context.people.filter((person) => person.state === "home").length;
  const tracksPeople = context.people.length > 0;
  return (
    <section className={`context-card ${detail.tone}`}>
      <div className="mode-mark">
        <Icon />
      </div>
      <div className="mode-copy">
        <p>HOUSEHOLD MODE</p>
        <h2>{detail.label}</h2>
        <strong>{context.evidence}</strong>
        {tracksPeople && (
          <div className="mt-2 flex flex-wrap gap-1.5" aria-label="Household presence">
            {context.people.map((person) => (
              <span
                key={person.id}
                className="inline-flex items-center gap-1.5 rounded-md bg-[var(--surface-muted)] px-2 py-1 text-[9px] font-semibold text-[var(--text-muted)]"
                title={person.source ?? undefined}
              >
                <span
                  className={`size-1.5 rounded-full ${
                    person.state === "home"
                      ? "bg-emerald-500"
                      : person.state === "away"
                        ? "bg-[var(--text-subtle)]"
                        : "bg-amber-500"
                  }`}
                />
                {person.name}
              </span>
            ))}
          </div>
        )}
        <small>
          <Clock3 />
          {context.next_action}
        </small>
      </div>
      <div className="mode-evidence">
        <span>{tracksPeople ? `${peopleHome}/${context.people.length}` : context.occupied_rooms.length}</span>
        <small>{tracksPeople ? "people home" : "occupied rooms"}</small>
      </div>
    </section>
  );
}

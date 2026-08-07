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
  return (
    <section className={`context-card ${detail.tone}`}>
      <div className="mode-mark">
        <Icon />
      </div>
      <div className="mode-copy">
        <p>HOUSEHOLD MODE</p>
        <h2>{detail.label}</h2>
        <strong>{context.evidence}</strong>
        <small>
          <Clock3 />
          {context.next_action}
        </small>
      </div>
      <div className="mode-evidence">
        <span>{context.occupied_rooms.length}</span>
        <small>occupied rooms</small>
      </div>
    </section>
  );
}

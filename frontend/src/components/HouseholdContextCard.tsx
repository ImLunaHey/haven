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
    return <section className="context-card [display:grid] [grid-template-columns:52px_minmax(0,1fr)_auto] [align-items:center] [gap:16px] [margin-top:14px] [padding:16px_18px] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [background:var(--surface)] [box-shadow:var(--panel-shadow)] [&.away]:[border-color:#dce6f5] [&.away]:[background:var(--surface)] [&.night]:[color:var(--text)] [&.night]:[border-color:#313c54] [&.night]:[background:var(--surface)] [&.holiday]:[border-color:#e7e0f4] [&.holiday]:[background:var(--surface)] [[data-theme=dark]_&.home]:[color:var(--text)] [[data-theme=dark]_&.home]:[border-color:var(--separator)] [[data-theme=dark]_&.home]:[background:var(--surface)] [[data-theme=dark]_&.away]:[color:var(--text)] [[data-theme=dark]_&.away]:[border-color:var(--separator)] [[data-theme=dark]_&.away]:[background:var(--surface)] [[data-theme=dark]_&.holiday]:[color:var(--text)] [[data-theme=dark]_&.holiday]:[border-color:var(--separator)] [[data-theme=dark]_&.holiday]:[background:var(--surface)] max-[720px]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[padding:13px] [color:var(--text)] [&.home]:[margin-top:14px] [&.home]:[padding:16px_18px] [&.home]:[border:1px_solid_var(--separator)] [&.home]:[border-radius:var(--panel-radius)] [&.home]:[color:var(--text)] [&.home]:[background:var(--surface)] [&.home]:[box-shadow:var(--panel-shadow)] [&.away]:[margin-top:14px] [&.away]:[padding:16px_18px] [&.away]:[border:1px_solid_var(--separator)] [&.away]:[border-radius:var(--panel-radius)] [&.away]:[color:var(--text)] [&.away]:[box-shadow:var(--panel-shadow)] [&.holiday]:[margin-top:14px] [&.holiday]:[padding:16px_18px] [&.holiday]:[border:1px_solid_var(--separator)] [&.holiday]:[border-radius:var(--panel-radius)] [&.holiday]:[color:var(--text)] [&.holiday]:[box-shadow:var(--panel-shadow)] [&.night]:[margin-top:14px] [&.night]:[padding:16px_18px] [&.night]:[border:1px_solid_var(--separator)] [&.night]:[border-radius:var(--panel-radius)] [&.night]:[box-shadow:var(--panel-shadow)] [[data-theme=dark]_&.night]:[border-color:var(--separator)] [[data-theme=dark]_&.night]:[background:var(--surface)] max-[720px]:[margin-top:10px] max-[720px]:[&.home]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.home]:[margin-top:10px] max-[720px]:[&.home]:[padding:13px] max-[720px]:[&.away]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.away]:[margin-top:10px] max-[720px]:[&.away]:[padding:13px] max-[720px]:[&.holiday]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.holiday]:[margin-top:10px] max-[720px]:[&.holiday]:[padding:13px] max-[720px]:[&.night]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.night]:[margin-top:10px] max-[720px]:[&.night]:[padding:13px] context-loading [display:block] [color:#78869a] [font-size:11px]">Reading your home…</section>;
  const detail = modeDetails[context.mode];
  const Icon = detail.icon;
  const peopleHome = context.people.filter((person) => person.state === "home").length;
  const tracksPeople = context.people.length > 0;
  return (
    <section className={`context-card [display:grid] [grid-template-columns:52px_minmax(0,1fr)_auto] [align-items:center] [gap:16px] [margin-top:14px] [padding:16px_18px] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [background:var(--surface)] [box-shadow:var(--panel-shadow)] [&.away]:[border-color:#dce6f5] [&.away]:[background:var(--surface)] [&.night]:[color:var(--text)] [&.night]:[border-color:#313c54] [&.night]:[background:var(--surface)] [&.holiday]:[border-color:#e7e0f4] [&.holiday]:[background:var(--surface)] [[data-theme=dark]_&.home]:[color:var(--text)] [[data-theme=dark]_&.home]:[border-color:var(--separator)] [[data-theme=dark]_&.home]:[background:var(--surface)] [[data-theme=dark]_&.away]:[color:var(--text)] [[data-theme=dark]_&.away]:[border-color:var(--separator)] [[data-theme=dark]_&.away]:[background:var(--surface)] [[data-theme=dark]_&.holiday]:[color:var(--text)] [[data-theme=dark]_&.holiday]:[border-color:var(--separator)] [[data-theme=dark]_&.holiday]:[background:var(--surface)] max-[720px]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[padding:13px] [color:var(--text)] [&.home]:[margin-top:14px] [&.home]:[padding:16px_18px] [&.home]:[border:1px_solid_var(--separator)] [&.home]:[border-radius:var(--panel-radius)] [&.home]:[color:var(--text)] [&.home]:[background:var(--surface)] [&.home]:[box-shadow:var(--panel-shadow)] [&.away]:[margin-top:14px] [&.away]:[padding:16px_18px] [&.away]:[border:1px_solid_var(--separator)] [&.away]:[border-radius:var(--panel-radius)] [&.away]:[color:var(--text)] [&.away]:[box-shadow:var(--panel-shadow)] [&.holiday]:[margin-top:14px] [&.holiday]:[padding:16px_18px] [&.holiday]:[border:1px_solid_var(--separator)] [&.holiday]:[border-radius:var(--panel-radius)] [&.holiday]:[color:var(--text)] [&.holiday]:[box-shadow:var(--panel-shadow)] [&.night]:[margin-top:14px] [&.night]:[padding:16px_18px] [&.night]:[border:1px_solid_var(--separator)] [&.night]:[border-radius:var(--panel-radius)] [&.night]:[box-shadow:var(--panel-shadow)] [[data-theme=dark]_&.night]:[border-color:var(--separator)] [[data-theme=dark]_&.night]:[background:var(--surface)] max-[720px]:[margin-top:10px] max-[720px]:[&.home]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.home]:[margin-top:10px] max-[720px]:[&.home]:[padding:13px] max-[720px]:[&.away]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.away]:[margin-top:10px] max-[720px]:[&.away]:[padding:13px] max-[720px]:[&.holiday]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.holiday]:[margin-top:10px] max-[720px]:[&.holiday]:[padding:13px] max-[720px]:[&.night]:[grid-template-columns:36px_minmax(0,1fr)] max-[720px]:[&.night]:[margin-top:10px] max-[720px]:[&.night]:[padding:13px] ${detail.tone}`}>
      <div className="mode-mark [display:grid] [place-items:center] [width:40px] [height:40px] [border-radius:7px] [color:var(--text-muted)] [background:var(--surface-muted)] [&_svg]:[width:23px] max-[720px]:[width:36px] max-[720px]:[height:36px] max-[720px]:[border-radius:14px] [[data-theme=dark]_&]:[color:var(--text-muted)] [[data-theme=dark]_&]:[background:var(--surface-muted)]">
        <Icon />
      </div>
      <div className="mode-copy [min-width:0] [&_p]:[margin:0_0_2px] [&_p]:[color:var(--success)] [&_p]:[font-size:8px] [&_p]:[font-weight:800] [&_p]:[letter-spacing:1.2px] [&_h2]:[margin:0_0_5px] [&_h2]:[font-size:17px] [&_strong]:[display:block] [&_strong]:[font-size:11px] [&_strong]:[font-weight:500] [&_small]:[display:flex] [&_small]:[align-items:center] [&_small]:[gap:5px] [&_small]:[margin-top:6px] [&_small]:[color:#728093] [&_small]:[font-size:9px] [&_small_svg]:[width:12px] [&_h2]:[margin-bottom:3px]">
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
      <div className="mode-evidence [min-width:90px] [padding-left:18px] [border-left:1px_solid_#d6e7df] [text-align:center] [&_span]:[display:block] [&_span]:[font-size:22px] [&_span]:[font-weight:650] [&_small]:[color:#798799] [&_small]:[font-size:9px] max-[720px]:[grid-column:2] max-[720px]:[display:flex] max-[720px]:[align-items:baseline] max-[720px]:[gap:5px] max-[720px]:[padding:0] max-[720px]:[border:0] max-[720px]:[text-align:left] max-[720px]:[&_span]:[font-size:13px] [border-color:var(--separator)]">
        <span>{tracksPeople ? `${peopleHome}/${context.people.length}` : context.occupied_rooms.length}</span>
        <small>{tracksPeople ? "people home" : "occupied rooms"}</small>
      </div>
    </section>
  );
}

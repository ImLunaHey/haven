import { CalendarClock } from "lucide-react";
import type { ScheduledRoutine } from "../types";

export default function ScheduleList({
  schedules,
  loading,
}: {
  schedules: ScheduledRoutine[];
  loading: boolean;
}) {
  if (loading)
    return <div className="schedule-empty [padding:18px_2px_8px] [border-top:1px_solid_var(--separator)] [color:var(--text-muted)] [font-size:10px]">Loading scheduled routines…</div>;
  if (!schedules.length)
    return (
      <div className="schedule-empty [padding:18px_2px_8px] [border-top:1px_solid_var(--separator)] [color:var(--text-muted)] [font-size:10px]">
        No timed routines yet. Add one to haven.toml and it will appear here
        without restarting.
      </div>
    );
  return (
    <div className="schedule-list [&_article]:[display:grid] [&_article]:[grid-template-columns:34px_minmax(0,1fr)_auto_auto] [&_article]:[align-items:center] [&_article]:[gap:10px] [&_article]:[padding:12px_0] [&_article]:[border-top:1px_solid_var(--separator)] [&_article>span]:[display:grid] [&_article>span]:[place-items:center] [&_article>span]:[width:34px] [&_article>span]:[height:34px] [&_article>span]:[border-radius:10px] [&_article>span]:[color:#795fb4] [&_article>span]:[background:#eee8f8] [&_svg]:[width:15px] [&_article>div]:[display:flex] [&_article>div]:[min-width:0] [&_article>div]:[flex-direction:column] [&_b]:[font-size:11px] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:9px] [&_time]:[font-size:13px] [&_time]:[font-weight:650] [&_time]:[font-variant-numeric:tabular-nums] [&_i]:[padding:5px_7px] [&_i]:[border-radius:8px] [&_i]:[color:var(--text-muted)] [&_i]:[background:var(--surface-muted)] [&_i]:[font-size:8px] [&_i]:[font-style:normal] [&_i.enabled]:[color:#278d66] [&_i.enabled]:[background:#e5f6ee] [[data-theme=dark]_&_article>span]:[color:#c4a8f3] [[data-theme=dark]_&_article>span]:[background:#342b40] [[data-theme=dark]_&_i.enabled]:[color:#72d3a6] [[data-theme=dark]_&_i.enabled]:[background:#1d3028] max-[720px]:[&_article]:[grid-template-columns:34px_minmax(0,1fr)_auto] max-[720px]:[&_i]:[grid-column:2] max-[720px]:[&_i]:[justify-self:start]">
      {schedules.map((schedule) => (
        <article key={schedule.id}>
          <span>
            <CalendarClock />
          </span>
          <div>
            <b>{schedule.name}</b>
            <small>Activates {schedule.scene}</small>
          </div>
          <time>{schedule.time}</time>
          <i className={schedule.enabled ? "enabled" : ""}>
            {schedule.enabled ? "Active" : "Paused"}
          </i>
        </article>
      ))}
    </div>
  );
}

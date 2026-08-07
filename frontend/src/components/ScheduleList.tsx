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
    return <div className="schedule-empty">Loading scheduled routines…</div>;
  if (!schedules.length)
    return (
      <div className="schedule-empty">
        No timed routines yet. Add one to haven.toml and it will appear here
        without restarting.
      </div>
    );
  return (
    <div className="schedule-list">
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

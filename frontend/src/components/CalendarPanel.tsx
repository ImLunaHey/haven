import { CalendarPlus, Trash2 } from "lucide-react";
import { useState } from "react";
import { useCalendarQuery } from "../queries/useCalendarQuery";
import { useCreateCalendarEvent } from "../queries/useCreateCalendarEvent";
import { useDeleteCalendarEvent } from "../queries/useDeleteCalendarEvent";

const calendarDateFormatter = new Intl.DateTimeFormat(undefined, { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });

function initialDateTime(hours = 0) {
  const date = new Date(Date.now() + hours * 3_600_000);
  date.setMinutes(Math.ceil(date.getMinutes() / 15) * 15, 0, 0);
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}T${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
}

export default function CalendarPanel() {
  const [title, setTitle] = useState("");
  const [start, setStart] = useState(() => initialDateTime());
  const [end, setEnd] = useState(() => initialDateTime(1));
  const { data: events = [], isPending } = useCalendarQuery();
  const createEvent = useCreateCalendarEvent();
  const deleteEvent = useDeleteCalendarEvent();
  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] planner-panel [padding:16px] [&_.panel-head>svg]:[width:18px] [&_.panel-head>svg]:[color:var(--accent)] calendar-panel [grid-column:1_/_-1] max-[760px]:[grid-column:auto]">
      <div className="panel-head"><div><h2>Calendar</h2><p>Schedules stay on this system.</p></div><CalendarPlus /></div>
      <form className="calendar-create [&_input]:[min-width:0] [&_input]:[padding:10px_11px] [&_input]:[border:1px_solid_var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_button]:[display:flex] [&_button]:[align-items:center] [&_button]:[justify-content:center] [&_button]:[gap:5px] [&_button_svg]:[width:14px] [display:grid] [grid-template-columns:minmax(0,1fr)_minmax(165px,auto)_minmax(165px,auto)_auto] [gap:8px] [margin:12px_0] [&_label]:[display:grid] [&_label]:[gap:4px] [&_label]:[color:var(--text-muted)] [&_label]:[font-size:9px] max-[760px]:[grid-template-columns:1fr]" onSubmit={(event) => {
        event.preventDefault();
        if (!title.trim()) return;
        createEvent.mutate({ title: title.trim(), start: new Date(start).toISOString(), end: new Date(end).toISOString(), all_day: false, location: null }, { onSuccess: () => setTitle("") });
      }}>
        <input aria-label="Event title" placeholder="New event" value={title} onChange={(event) => setTitle(event.target.value)} required />
        <label>Starts<input aria-label="Event start" type="datetime-local" value={start} onChange={(event) => setStart(event.target.value)} required /></label>
        <label>Ends<input aria-label="Event end" type="datetime-local" value={end} min={start} onChange={(event) => setEnd(event.target.value)} required /></label>
        <button className="secondary" type="submit" disabled={!title.trim() || createEvent.isPending}><CalendarPlus />Add event</button>
      </form>
      <div className="calendar-list [display:grid]">
        {!isPending && events.length === 0 && <p className="planner-empty [color:var(--text-muted)] [font-size:11px]">No upcoming events.</p>}
        {events.map((event) => (
          <div className="calendar-row [&_svg]:[width:14px] [display:grid] [align-items:center] [gap:9px] [min-height:44px] [border-bottom:1px_solid_var(--separator)] [grid-template-columns:minmax(150px,auto)_minmax(0,1fr)_30px] [&_time]:[color:var(--text-muted)] [&_time]:[font-size:11px] max-[760px]:[grid-template-columns:1fr_30px] max-[760px]:[&_time]:[grid-column:1_/_-1] max-[760px]:[&_time]:[padding-top:8px]" key={event.id}>
            <time dateTime={event.start}>{calendarDateFormatter.format(new Date(event.start))}</time>
            <span>{event.title}</span>
            <button className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" aria-label={`Delete ${event.title}`} onClick={() => deleteEvent.mutate(event.id)}><Trash2 /></button>
          </div>
        ))}
      </div>
    </section>
  );
}

import { CalendarPlus, Trash2 } from "lucide-react";
import { useState } from "react";
import { useCalendarQuery } from "../queries/useCalendarQuery";
import { useCreateCalendarEvent } from "../queries/useCreateCalendarEvent";
import { useDeleteCalendarEvent } from "../queries/useDeleteCalendarEvent";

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
    <section className="panel planner-panel calendar-panel">
      <div className="panel-head"><div><h2>Calendar</h2><p>Schedules stay on this system.</p></div><CalendarPlus /></div>
      <form className="calendar-create" onSubmit={(event) => {
        event.preventDefault();
        if (!title.trim()) return;
        createEvent.mutate({ title: title.trim(), start: new Date(start).toISOString(), end: new Date(end).toISOString(), all_day: false, location: null }, { onSuccess: () => setTitle("") });
      }}>
        <input aria-label="Event title" placeholder="New event" value={title} onChange={(event) => setTitle(event.target.value)} required />
        <label>Starts<input aria-label="Event start" type="datetime-local" value={start} onChange={(event) => setStart(event.target.value)} required /></label>
        <label>Ends<input aria-label="Event end" type="datetime-local" value={end} min={start} onChange={(event) => setEnd(event.target.value)} required /></label>
        <button className="secondary" type="submit" disabled={!title.trim() || createEvent.isPending}><CalendarPlus />Add event</button>
      </form>
      <div className="calendar-list">
        {!isPending && events.length === 0 && <p className="planner-empty">No upcoming events.</p>}
        {events.map((event) => (
          <div className="calendar-row" key={event.id}>
            <time dateTime={event.start}>{new Intl.DateTimeFormat(undefined, { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }).format(new Date(event.start))}</time>
            <span>{event.title}</span>
            <button className="icon-action" aria-label={`Delete ${event.title}`} onClick={() => deleteEvent.mutate(event.id)}><Trash2 /></button>
          </div>
        ))}
      </div>
    </section>
  );
}

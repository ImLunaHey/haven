import { PageHeader } from "../components/PageHeader";

const flow = [
  ["Integration", "A local radio, LAN API, MQTT adapter or explicit virtual device emits a typed event."],
  ["Event bus", "The in-process Tokio bus gives persistence, history and automation the same ordered fact."],
  ["State engine", "Current capability state changes only from accepted events, never from frontend assumptions."],
  ["Automation", "Triggers, conditions and restart-safe actions execute against the same domain model."],
  ["Realtime", "WebSocket messages invalidate TanStack queries and update controls without a refresh."],
] as const;

export const ArchitecturePage = () => (
  <div>
    <PageHeader
      description="Haven is a modular monolith: one Rust service, one PostgreSQL database and one event vocabulary. Integration complexity stays at the boundary."
      eyebrow="Architecture"
      title="Every state change tells the same story."
    />
    <ol className="mt-10 grid gap-3">
      {flow.map(([title, description], index) => (
        <li className="grid gap-3 rounded-2xl border border-line bg-surface p-5 sm:grid-cols-[2.5rem_9rem_1fr] sm:items-start" key={title}>
          <span className="grid size-8 place-items-center rounded-lg bg-selected text-xs font-semibold tabular-nums text-strong">{String(index + 1).padStart(2, "0")}</span>
          <h2 className="text-sm font-semibold text-strong sm:pt-1.5">{title}</h2>
          <p className="text-sm leading-6 text-muted sm:pt-1">{description}</p>
        </li>
      ))}
    </ol>
    <section className="mt-12 grid gap-8 border-t border-line pt-10 md:grid-cols-3">
      <div>
        <h2 className="text-sm font-semibold text-strong">Domain first</h2>
        <p className="mt-2 text-sm leading-6 text-muted">Homes contain areas, rooms, devices and explicit capabilities. Zigbee clusters and vendor identifiers stay in metadata.</p>
      </div>
      <div>
        <h2 className="text-sm font-semibold text-strong">Durable behavior</h2>
        <p className="mt-2 text-sm leading-6 text-muted">Rule runs, delays, wait deadlines, scene restore points and recent history survive service restarts.</p>
      </div>
      <div>
        <h2 className="text-sm font-semibold text-strong">Replaceable edges</h2>
        <p className="mt-2 text-sm leading-6 text-muted">The adapter API and native integrations converge on DeviceEvent, so transports can evolve without rewriting UI features.</p>
      </div>
    </section>
  </div>
);

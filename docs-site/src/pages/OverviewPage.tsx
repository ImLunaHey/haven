import { DocLinkCard } from "../components/DocLinkCard";
import { PageHeader } from "../components/PageHeader";

const cards = [
  {
    eyebrow: "Run it",
    title: "Start a local Haven stack",
    description: "Bring up PostgreSQL, the Rust service and live React application without hiding the network model.",
    to: "/getting-started",
  },
  {
    eyebrow: "Understand it",
    title: "Follow one event end to end",
    description: "See how every physical, virtual and integration update crosses the same typed state pipeline.",
    to: "/architecture",
  },
  {
    eyebrow: "Verify it",
    title: "Check integration coverage",
    description: "Search all 1,215 named Home Assistant integrations and see exactly what Haven does today.",
    to: "/compatibility",
  },
];

export const OverviewPage = () => (
  <div>
    <PageHeader
      description="Haven keeps protocols under the floorboards. People interact with rooms, devices and routines while a typed Rust core handles state, history, automation and recovery locally."
      eyebrow="Haven platform"
      title="The home is the product. The infrastructure is implementation detail."
    />
    <div className="mt-10 grid gap-4 md:grid-cols-3">
      {cards.map((card) => (
        <DocLinkCard key={card.to} {...card} />
      ))}
    </div>
    <section className="mt-12 grid gap-8 border-t border-line pt-10 lg:grid-cols-[1fr_1.5fr]">
      <div>
        <p className="text-xs font-semibold uppercase tracking-[0.14em] text-accent">Operating principles</p>
        <h2 className="mt-3 text-2xl font-semibold tracking-[-0.03em] text-strong">Calm above. Strict below.</h2>
      </div>
      <div className="grid gap-6 sm:grid-cols-2">
        <div>
          <h3 className="text-sm font-semibold text-strong">Local by default</h3>
          <p className="mt-2 text-sm leading-6 text-muted">State, history, rules, credentials and media proxies remain on the owner’s system.</p>
        </div>
        <div>
          <h3 className="text-sm font-semibold text-strong">One event path</h3>
          <p className="mt-2 text-sm leading-6 text-muted">Simulators and physical radios cannot bypass persistence, automation or realtime updates.</p>
        </div>
        <div>
          <h3 className="text-sm font-semibold text-strong">Typed capabilities</h3>
          <p className="mt-2 text-sm leading-6 text-muted">Normal UI code sees temperature, brightness and presence—not vendor payload fields.</p>
        </div>
        <div>
          <h3 className="text-sm font-semibold text-strong">Evidence over promises</h3>
          <p className="mt-2 text-sm leading-6 text-muted">Coverage labels separate implemented models, software tests and physical certification.</p>
        </div>
      </div>
    </section>
  </div>
);

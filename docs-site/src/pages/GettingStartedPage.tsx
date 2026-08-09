import { CodeBlock } from "../components/CodeBlock";
import { PageHeader } from "../components/PageHeader";

const commands = `cp haven.example.toml haven.toml
docker compose up -d postgres mqtt

# Terminal 1
cd backend && cargo run

# Terminal 2
cd frontend && npm run dev -- --host 0.0.0.0`;

const zwaveCommands = `cd zwave-driver
pnpm install

# Then enable Z-Wave from Settings.
# Haven hot-reloads haven.toml and owns the radio.`;

export const GettingStartedPage = () => (
  <div>
    <PageHeader
      description="The default development loop runs PostgreSQL and MQTT in Docker while Rust and Vite stay local for fast rebuilds and HMR."
      eyebrow="Get started"
      title="A real stack in three small processes."
    />
    <div className="mt-10 grid grid-cols-[minmax(0,1fr)] gap-8 lg:grid-cols-[minmax(0,1fr)_18rem]">
      <div className="grid min-w-0 grid-cols-[minmax(0,1fr)] gap-8">
        <CodeBlock label="Local development">{commands}</CodeBlock>
        <section>
          <h2 className="text-xl font-semibold tracking-[-0.02em] text-strong">Open the application</h2>
          <p className="mt-3 text-sm leading-7 text-muted">
            Use <code className="rounded bg-selected px-1.5 py-0.5 font-mono text-xs text-strong">http://localhost:5173</code> on the host. Vite proxies API and realtime traffic to Rust, so the same frontend address also works over LAN and Tailscale without browser code that assumes localhost.
          </p>
        </section>
        <section>
          <h2 className="text-xl font-semibold tracking-[-0.02em] text-strong">Optional native Z-Wave</h2>
          <p className="mt-3 mb-4 text-sm leading-7 text-muted">Install the bundled radio driver only when a Z-Wave controller will be attached.</p>
          <CodeBlock label="Z-Wave driver">{zwaveCommands}</CodeBlock>
        </section>
      </div>
      <aside className="h-fit rounded-2xl border border-line bg-surface p-5">
        <h2 className="text-sm font-semibold text-strong">Expected ports</h2>
        <dl className="mt-4 grid gap-4 text-sm">
          <div>
            <dt className="text-xs text-subtle">Frontend</dt>
            <dd className="mt-1 font-mono text-strong">0.0.0.0:5173</dd>
          </div>
          <div>
            <dt className="text-xs text-subtle">Backend</dt>
            <dd className="mt-1 font-mono text-strong">0.0.0.0:8080</dd>
          </div>
          <div>
            <dt className="text-xs text-subtle">Documentation</dt>
            <dd className="mt-1 font-mono text-strong">0.0.0.0:5174</dd>
          </div>
        </dl>
      </aside>
    </div>
  </div>
);

import { ExternalLink } from "lucide-react";
import type { IntegrationCompatibility } from "../data/types";
import { SupportBadge } from "./SupportBadge";

interface IntegrationCardProps {
  integration: IntegrationCompatibility;
}

export const IntegrationCard = ({ integration }: IntegrationCardProps) => (
  <article className="rounded-2xl border border-line bg-surface p-4">
    <div className="flex min-w-0 items-start justify-between gap-3">
      <div className="min-w-0">
        <h2 className="truncate text-sm font-semibold text-strong">{integration.name}</h2>
        <p className="mt-0.5 truncate font-mono text-[11px] text-subtle">{integration.domain}</p>
      </div>
      <SupportBadge level={integration.level} />
    </div>
    <p className="mt-3 text-sm leading-6 text-muted">{integration.supportSummary}</p>
    <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-line pt-3">
      <span className="text-xs text-subtle">{integration.evidence ?? "Named integration"}</span>
      <a
        className="inline-flex min-h-9 items-center gap-1.5 rounded-lg px-2 text-xs font-semibold text-accent transition hover:bg-hover focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        href={`https://www.home-assistant.io/integrations/${integration.domain}`}
        rel="noreferrer"
        target="_blank"
      >
        Home Assistant
        <ExternalLink aria-hidden="true" size={13} />
      </a>
    </div>
  </article>
);

import { useMemo, useState } from "react";
import { CompatibilityFilters } from "../components/CompatibilityFilters";
import { IntegrationTable } from "../components/IntegrationTable";
import { PageHeader } from "../components/PageHeader";
import { SupportSummary } from "../components/SupportSummary";
import { integrationCatalogue, integrationSourceUrl } from "../data/catalogue";
import { supportLevelDescriptions, supportLevelLabels } from "../data/supportLevels";
import type { SupportLevel } from "../data/types";

export const CompatibilityPage = () => {
  const [query, setQuery] = useState("");
  const [level, setLevel] = useState<SupportLevel | "all">("all");

  const filtered = useMemo(() => {
    const normalized = query.trim().toLocaleLowerCase();
    return integrationCatalogue.filter((integration) => {
      if (level !== "all" && integration.level !== level) return false;
      if (!normalized) return true;
      return [
        integration.name,
        integration.domain,
        integration.supportSummary,
      ].some((value) => value.toLocaleLowerCase().includes(normalized));
    });
  }, [level, query]);

  return (
    <div>
      <PageHeader
        description="Every named Home Assistant integration is listed. Haven support is an explicit, manually reviewed claim; a shared protocol or matching capability is labelled separately from a native integration."
        eyebrow="Compatibility"
        title="Know what works before you buy hardware."
      />
      <SupportSummary integrations={integrationCatalogue} />
      <section className="mt-6 rounded-2xl border border-line bg-surface p-5">
        <h2 className="text-sm font-semibold text-strong">How to read this catalogue</h2>
        <div className="mt-4 grid gap-4 text-xs leading-5 text-muted sm:grid-cols-2 lg:grid-cols-4">
          {Object.entries(supportLevelDescriptions).map(([key, description]) => (
            <div key={key}>
              <p className="font-semibold text-strong">{supportLevelLabels[key as SupportLevel]}</p>
              <p className="mt-1">{description}</p>
            </div>
          ))}
        </div>
      </section>
      <CompatibilityFilters
        level={level}
        onLevelChange={setLevel}
        onQueryChange={setQuery}
        query={query}
      />
      <div className="mt-4 flex flex-wrap items-center justify-between gap-2 text-xs text-subtle">
        <p aria-live="polite">Showing {filtered.length.toLocaleString("en-GB")} of {integrationCatalogue.length.toLocaleString("en-GB")} integrations</p>
        <a className="inline-flex min-h-8 items-center rounded-lg text-accent outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent" href={integrationSourceUrl} rel="noreferrer" target="_blank">
          Integration names: Home Assistant
        </a>
      </div>
      <IntegrationTable integrations={filtered} />
    </div>
  );
};

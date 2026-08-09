import { supportLevelLabels, supportLevelOrder } from "../data/supportLevels";
import type { IntegrationCompatibility, SupportLevel } from "../data/types";

interface SupportSummaryProps {
  integrations: IntegrationCompatibility[];
}

export const SupportSummary = ({ integrations }: SupportSummaryProps) => {
  const counts = integrations.reduce<Record<SupportLevel, number>>(
    (result, integration) => ({ ...result, [integration.level]: result[integration.level] + 1 }),
    { supported: 0, partial: 0, protocol: 0, unsupported: 0, "not-applicable": 0 },
  );

  return (
    <dl className="mt-8 grid grid-cols-2 gap-px overflow-hidden rounded-2xl border border-line bg-line sm:grid-cols-5">
      {supportLevelOrder.map((level) => (
        <div className="bg-surface px-4 py-4 last:col-span-2 sm:last:col-span-1 sm:px-5" key={level}>
          <dt className="text-xs text-muted">{supportLevelLabels[level]}</dt>
          <dd className="mt-1 text-xl font-semibold tabular-nums text-strong">
            {counts[level].toLocaleString("en-GB")}
          </dd>
        </div>
      ))}
    </dl>
  );
};

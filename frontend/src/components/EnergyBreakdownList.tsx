import type { EnergyBreakdown } from "../types";
import { formatEnergy, formatPower } from "../energy";

export default function EnergyBreakdownList({
  title,
  items,
  emptyMessage,
}: {
  title: string;
  items: EnergyBreakdown[];
  emptyMessage: string;
}) {
  const includesEstimates = items.some((item) => item.estimated_power_w > 0);

  return (
    <section className="panel energy-breakdown">
      <div className="energy-breakdown-head">
        <h2>{title}</h2>
        <span>{includesEstimates ? "Live + estimates" : "Live"}</span>
      </div>
      {items.length === 0 ? (
        <p className="energy-breakdown-empty">{emptyMessage}</p>
      ) : (
        <div className="energy-breakdown-rows">
          {items.map((item) => (
            <article key={item.id}>
              <div className="energy-breakdown-label">
                <b className="flex min-w-0 items-center gap-2">
                  <span className="truncate">{item.name}</span>
                  {item.estimated_power_w > 0 && (
                    <small className="shrink-0 rounded-full bg-amber-500/10 px-1.5 py-0.5 text-[8px] font-bold uppercase tracking-[.08em] text-amber-600 dark:text-amber-400">
                      {item.measured_power_w > 0 ? "Includes estimate" : "Estimated"}
                    </small>
                  )}
                </b>
                <span>{formatPower(item.power_w)}</span>
              </div>
              <div className="energy-bar" aria-label={`${item.name} ${item.share_percent.toFixed(1)} percent`}>
                <span style={{ width: `${Math.max(1, item.share_percent)}%` }} />
              </div>
              <div className="energy-breakdown-meta">
                <small>{item.share_percent.toFixed(1)}% of current use</small>
                {item.energy_today_kwh != null && <small>{formatEnergy(item.energy_today_kwh)} today</small>}
              </div>
            </article>
          ))}
        </div>
      )}
    </section>
  );
}

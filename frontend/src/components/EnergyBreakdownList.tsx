import { AlertTriangle, ChevronDown, CornerDownRight } from "lucide-react";
import { useState } from "react";
import type { EnergyBreakdown } from "../types";
import { formatEnergy, formatPower } from "../energy";

export default function EnergyBreakdownList({
  title,
  items,
  emptyMessage,
  embedded = false,
  showHeader = true,
  onOpenDetail,
}: {
  title: string;
  items: EnergyBreakdown[];
  emptyMessage: string;
  embedded?: boolean;
  showHeader?: boolean;
  onOpenDetail?: (item: EnergyBreakdown) => void;
}) {
  const includesEstimates = items.some((item) => item.estimated_power_w > 0);
  const [expandedId, setExpandedId] = useState<string | null>(null);

  return (
    <section className={`${embedded ? "" : "panel"} energy-breakdown`}>
      {showHeader && <div className="energy-breakdown-head">
        <h2>{title}</h2>
        <span>{includesEstimates ? "Live + estimates" : "Live"}</span>
      </div>}
      {items.length === 0 ? (
        <p className="energy-breakdown-empty">{emptyMessage}</p>
      ) : (
        <div className="energy-breakdown-rows">
          {items.map((item) => (
            <article className={expandedId === item.id ? "expanded" : ""} key={item.id}>
              <button
                aria-expanded={expandedId === item.id}
                aria-label={`${expandedId === item.id ? "Hide" : "Show"} details for ${item.name}`}
                className="energy-breakdown-trigger"
                onClick={() => setExpandedId((current) => current === item.id ? null : item.id)}
                type="button"
              >
                <div className="energy-breakdown-label">
                  <b className="flex min-w-0 items-center gap-2">
                    <span className="truncate">{item.name}</span>
                    {item.estimated_power_w > 0 && (
                      <small className="shrink-0 rounded-full bg-amber-500/10 px-1.5 py-0.5 text-[8px] font-bold uppercase tracking-[.08em] text-amber-600 dark:text-amber-400">
                        {item.measured_power_w > 0 ? "Includes estimate" : "Estimated"}
                      </small>
                    )}
                    {item.parent_device_name && (
                      <small className="inline-flex shrink-0 items-center gap-1 rounded-full bg-[var(--accent-soft)] px-1.5 py-0.5 text-[8px] font-bold text-[var(--accent)]"><CornerDownRight className="size-2.5" />Included</small>
                    )}
                  </b>
                  <span className="flex items-center gap-1">{formatPower(item.power_w)}<ChevronDown className="size-3" /></span>
                </div>
                <div className="energy-bar" aria-label={`${item.name} ${item.share_percent.toFixed(1)} percent`}>
                  <span style={{ width: `${Math.max(1, item.share_percent)}%` }} />
                </div>
                <div className="energy-breakdown-meta">
                  <small>{item.share_percent.toFixed(1)}% of current use</small>
                  {item.parent_device_name && <small>Included in {item.parent_device_name}</small>}
                  {item.downstream_unmetered_w > 0 && <small>{formatPower(item.downstream_unmetered_w)} not separately metered downstream</small>}
                  {item.energy_today_kwh != null && <small>{formatEnergy(item.energy_today_kwh)} today</small>}
                </div>
              </button>
              {expandedId === item.id && (
                <div className="energy-breakdown-details">
                  <span><small>Reported total</small><b>{formatPower(item.power_w)}</b></span>
                  <span><small>Home contribution</small><b>{formatPower(item.home_contribution_w)}</b></span>
                  <span><small>Measured</small><b>{formatPower(item.measured_power_w)}</b></span>
                  <span><small>Estimated</small><b>{formatPower(item.estimated_power_w)}</b></span>
                  <span><small>Today</small><b>{item.energy_today_kwh == null ? "—" : formatEnergy(item.energy_today_kwh)}</b></span>
                  {item.parent_device_name && <span><small>Fed by</small><b>{item.parent_device_name}</b></span>}
                  {item.metering_warning && <p className="col-span-full m-0 flex items-start gap-1.5 text-[9px] text-[var(--warning)]"><AlertTriangle className="mt-0.5 size-3 shrink-0" />{item.metering_warning}</p>}
                  {onOpenDetail && <button className="primary col-span-full justify-self-start" onClick={() => onOpenDetail(item)} type="button">View history and forecast</button>}
                </div>
              )}
            </article>
          ))}
        </div>
      )}
    </section>
  );
}

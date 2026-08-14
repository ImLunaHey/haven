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
    <section className={`${embedded ? "" : "panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)]"} energy-breakdown [min-width:0]`}>
      {showHeader && <div className="energy-breakdown-head [display:flex] [align-items:center] [justify-content:space-between] [gap:10px] [margin-bottom:6px] [&_h2]:[font-size:14px] [&>span]:[padding:3px_7px] [&>span]:[border-radius:999px] [&>span]:[color:#16835f] [&>span]:[background:#e5f7ef] [&>span]:[font-size:9px] [&>span]:[font-weight:650] [&>span]:[text-transform:uppercase] [[data-theme=dark]_&>span]:[color:var(--text-muted)] [[data-theme=dark]_&>span]:[background:var(--surface-muted)]">
        <h2>{title}</h2>
        <span>{includesEstimates ? "Live + estimates" : "Live"}</span>
      </div>}
      {items.length === 0 ? (
        <p className="energy-breakdown-empty [color:var(--text-muted)] [font-size:9px]">{emptyMessage}</p>
      ) : (
        <div className="energy-breakdown-rows [&_article]:[padding:11px_0] [&_article]:[border-top:1px_solid_var(--separator)] [&_article.expanded_.energy-breakdown-trigger_svg]:[transform:rotate(180deg)]">
          {items.map((item) => (
            <article className={expandedId === item.id ? "expanded" : ""} key={item.id}>
              <button
                aria-expanded={expandedId === item.id}
                aria-label={`${expandedId === item.id ? "Hide" : "Show"} details for ${item.name}`}
                className="energy-breakdown-trigger [width:100%] [padding:0] [border:0] [color:inherit] [background:transparent] [font:inherit] [text-align:left] [&_svg]:[transition:transform_.16s_ease]"
                onClick={() => setExpandedId((current) => current === item.id ? null : item.id)}
                type="button"
              >
                <div className="energy-breakdown-label [display:flex] [align-items:center] [justify-content:space-between] [gap:10px] [&_b]:[font-size:12px] [&_span]:[font-size:12px] [&_span]:[color:var(--text-muted)]">
                  <b className="flex min-w-0 items-center gap-2">
                    <span className="truncate">{item.name}</span>
                    {item.estimated_power_w > 0 && (
                      <small className="shrink-0 rounded-full bg-amber-500/10 px-1.5 py-0.5 text-[8px] font-bold uppercase tracking-[.08em] text-amber-600 [[data-theme=dark]_&]:text-amber-400">
                        {item.measured_power_w > 0 ? "Includes estimate" : "Estimated"}
                      </small>
                    )}
                    {item.parent_device_name && (
                      <small className="inline-flex shrink-0 items-center gap-1 rounded-full bg-[var(--accent-soft)] px-1.5 py-0.5 text-[8px] font-bold text-[var(--accent)]"><CornerDownRight className="size-2.5" />Included</small>
                    )}
                  </b>
                  <span className="flex items-center gap-1">{formatPower(item.power_w)}<ChevronDown className="size-3" /></span>
                </div>
                <div className="energy-bar [height:4px] [margin:7px_0_5px] [overflow:hidden] [border-radius:999px] [background:var(--surface-muted)] [&_span]:[display:block] [&_span]:[max-width:100%] [&_span]:[height:100%] [&_span]:[border-radius:inherit] [&_span]:[background:var(--accent)]" aria-label={`${item.name} ${item.share_percent.toFixed(1)} percent`}>
                  <span style={{ width: `${Math.max(1, item.share_percent)}%` }} />
                </div>
                <div className="energy-breakdown-meta [display:flex] [align-items:center] [justify-content:space-between] [gap:10px] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:9px]">
                  <small>{item.share_percent.toFixed(1)}% of current use</small>
                  {item.parent_device_name && <small>Included in {item.parent_device_name}</small>}
                  {item.downstream_unmetered_w > 0 && <small>{formatPower(item.downstream_unmetered_w)} not separately metered downstream</small>}
                  {item.energy_today_kwh != null && <small>{formatEnergy(item.energy_today_kwh)} today</small>}
                </div>
              </button>
              {expandedId === item.id && (
                <div className="energy-breakdown-details [display:grid] [grid-template-columns:repeat(3,minmax(0,1fr))] [gap:6px] [margin-top:9px] [&>span]:[padding:8px] [&>span]:[border-radius:6px] [&>span]:[background:var(--surface-muted)] [&_small]:[display:block] [&_small]:[font-size:9px] [&_b]:[display:block] [&_b]:[font-size:9px] [&_small]:[color:var(--text-muted)] [&_b]:[margin-top:2px]">
                  <span><small>Reported total</small><b>{formatPower(item.power_w)}</b></span>
                  <span><small>Home contribution</small><b>{formatPower(item.home_contribution_w)}</b></span>
                  <span><small>Measured</small><b>{formatPower(item.measured_power_w)}</b></span>
                  <span><small>Estimated</small><b>{formatPower(item.estimated_power_w)}</b></span>
                  <span><small>Today</small><b>{item.energy_today_kwh == null ? "—" : formatEnergy(item.energy_today_kwh)}</b></span>
                  {item.parent_device_name && <span><small>Fed by</small><b>{item.parent_device_name}</b></span>}
                  {item.metering_warning && <p className="col-span-full m-0 flex items-start gap-1.5 text-[9px] text-[var(--warning)]"><AlertTriangle className="mt-0.5 size-3 shrink-0" />{item.metering_warning}</p>}
                  {onOpenDetail && <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] col-span-full justify-self-start" onClick={() => onOpenDetail(item)} type="button">View history and forecast</button>}
                </div>
              )}
            </article>
          ))}
        </div>
      )}
    </section>
  );
}

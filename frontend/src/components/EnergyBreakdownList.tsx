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
  return (
    <section className="panel energy-breakdown">
      <div className="energy-breakdown-head">
        <h2>{title}</h2>
        <span>Live</span>
      </div>
      {items.length === 0 ? (
        <p className="energy-breakdown-empty">{emptyMessage}</p>
      ) : (
        <div className="energy-breakdown-rows">
          {items.map((item) => (
            <article key={item.id}>
              <div className="energy-breakdown-label">
                <b>{item.name}</b>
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

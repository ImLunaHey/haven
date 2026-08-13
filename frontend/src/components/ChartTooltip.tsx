import type { ReactNode } from "react";

export type ChartTooltipItem = {
  color?: string;
  label: ReactNode;
  value: ReactNode;
};

export default function ChartTooltip({
  active = true,
  detail,
  footer,
  items = [],
  title,
}: {
  active?: boolean;
  detail?: ReactNode;
  footer?: ReactNode;
  items?: ChartTooltipItem[];
  title?: ReactNode;
}) {
  if (!active) return null;

  return (
    <div
      className="min-w-32 rounded-[10px] border border-[var(--separator)] bg-[var(--surface-solid)] px-3 py-2 text-[10px] text-[var(--text)] shadow-xl"
      data-chart-tooltip
    >
      {title != null && <b className="mb-1 block text-[11px] font-semibold">{title}</b>}
      {detail != null && <span className="block text-[var(--text-muted)]">{detail}</span>}
      {items.length > 0 && (
        <dl className="m-0 grid gap-1">
          {items.map((item, index) => (
            <div className="flex items-center justify-between gap-4" key={index}>
              <dt className="flex items-center gap-1.5 text-[var(--text-muted)]">
                {item.color && <i aria-hidden="true" className="size-1.5 shrink-0 rounded-full" style={{ backgroundColor: item.color }} />}
                {item.label}
              </dt>
              <dd className="m-0 font-semibold text-[var(--text)]">{item.value}</dd>
            </div>
          ))}
        </dl>
      )}
      {footer != null && <small className="mt-1.5 block text-[9px] text-[var(--text-muted)]">{footer}</small>}
    </div>
  );
}

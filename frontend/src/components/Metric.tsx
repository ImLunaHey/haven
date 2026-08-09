import type { ReactNode } from "react";
export default function Metric({
  icon,
  label,
  value,
}: {
  icon: ReactNode;
  label: string;
  value: string;
}) {
  return (
    <div className="flex min-h-15.5 min-w-0 items-center gap-2.5 px-3.5 py-2.5 [&+&]:border-l [&+&]:border-[var(--separator)] max-[450px]:[&:nth-child(3)]:border-l-0">
      <span className="grid size-7.5 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)] [&>svg]:size-4">{icon}</span>
      <div className="flex min-w-0 flex-col">
        <b className="whitespace-nowrap text-[13px]">{value}</b>
        <small className="text-[9px] text-[var(--text-muted)]">{label}</small>
      </div>
    </div>
  );
}

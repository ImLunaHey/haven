import { Activity, Check } from "lucide-react";
export default function SettingRow({
  label,
  value,
  good,
}: {
  label: string;
  value: string;
  good?: boolean;
}) {
  return (
    <div className="flex items-center border-t border-[var(--separator)] px-0.5 py-3">
      <div className="flex flex-1 flex-col">
        <b className="text-xs">{label}</b>
        <small className="mt-0.5 text-[10px] capitalize text-[var(--text-muted)]">{value}</small>
      </div>
      <span className={`grid size-7 place-items-center rounded-full ${good ? "bg-emerald-500/10 text-emerald-500" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
        {good ? <Check className="size-3.5" /> : <Activity className="size-3.5" />}
      </span>
    </div>
  );
}

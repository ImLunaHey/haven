import { formatCapabilityHistoryValue } from "./capabilityHistoryFormat";

export default function CapabilityHistoryStatistic({
  label,
  value,
  unit,
}: {
  label: string;
  value?: number;
  unit?: string | null;
}) {
  return (
    <div className="min-w-0 px-3 text-center">
      <dt className="text-[9px] text-[var(--text-muted)]">{label}</dt>
      <dd className="m-0 mt-0.5 truncate text-xs font-semibold">
        {value === undefined ? "—" : formatCapabilityHistoryValue(value, unit)}
      </dd>
    </div>
  );
}

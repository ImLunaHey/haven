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
    <div className="setting-row">
      <div>
        <b>{label}</b>
        <small>{value}</small>
      </div>
      <span className={good ? "status-good" : "status-neutral"}>
        {good ? <Check /> : <Activity />}
      </span>
    </div>
  );
}

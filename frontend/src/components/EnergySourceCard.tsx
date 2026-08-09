import type { ReactNode } from "react";

export default function EnergySourceCard({
  icon,
  label,
  value,
  detail,
  tone,
}: {
  icon: ReactNode;
  label: string;
  value: string;
  detail: string;
  tone: "home" | "solar" | "battery" | "grid";
}) {
  return (
    <article className={`energy-source-card ${tone}`}>
      <span className="energy-source-icon">{icon}</span>
      <div>
        <small>{label}</small>
        <strong>{value}</strong>
        <p>{detail}</p>
      </div>
    </article>
  );
}

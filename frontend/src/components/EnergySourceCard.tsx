import { ChevronRight } from "lucide-react";
import type { ReactNode } from "react";

export default function EnergySourceCard({
  icon,
  label,
  value,
  detail,
  tone,
  selected = false,
  onSelect,
}: {
  icon: ReactNode;
  label: string;
  value: string;
  detail: string;
  tone: "home" | "solar" | "battery" | "grid";
  selected?: boolean;
  onSelect?: () => void;
}) {
  const content = (
    <>
      <span className="energy-source-icon">{icon}</span>
      <div>
        <small>{label}</small>
        <strong>{value}</strong>
        <p>{detail}</p>
      </div>
      {onSelect && <ChevronRight className="energy-source-chevron" aria-hidden="true" />}
    </>
  );
  if (onSelect) {
    return (
      <button aria-pressed={selected} className={`energy-source-card ${tone} ${selected ? "selected" : ""}`} onClick={onSelect} type="button">
        {content}
      </button>
    );
  }
  return <article className={`energy-source-card ${tone}`}>{content}</article>;
}

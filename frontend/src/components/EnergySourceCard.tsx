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
      <span className="energy-source-icon [display:grid] [flex:0_0_34px] [width:34px] [height:34px] [place-items:center] [border-radius:10px] [color:var(--text-muted)] [background:var(--surface-muted)] [&_svg]:[width:17px] [&_svg]:[height:17px]">{icon}</span>
      <div>
        <small>{label}</small>
        <strong>{value}</strong>
        <p>{detail}</p>
      </div>
      {onSelect && <ChevronRight className="energy-source-chevron [width:14px] [margin:auto_0_auto_auto] [color:var(--text-muted)] [transition:transform_.16s_ease]" aria-hidden="true" />}
    </>
  );
  if (onSelect) {
    return (
      <button aria-pressed={selected} className={`energy-source-card [display:flex] [min-width:0] [gap:12px] [padding:16px] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [background:var(--surface)] [box-shadow:var(--panel-shadow)] [button&]:[position:relative] [button&]:[align-items:flex-start] [button&]:[color:var(--text)] [button&]:[font:inherit] [button&]:[text-align:left] [button&]:[transition:border-color_.16s_ease,background_.16s_ease,transform_.16s_ease] [button&:hover]:[border-color:color-mix(in_srgb,var(--accent)_34%,var(--separator))] [button&:hover]:[background:color-mix(in_srgb,var(--accent-soft)_24%,var(--surface))] [button&:hover]:[transform:translateY(-1px)] [button&.selected]:[border-color:color-mix(in_srgb,var(--accent)_68%,var(--separator))] [button&.selected]:[box-shadow:0_0_0_1px_color-mix(in_srgb,var(--accent)_16%,transparent),var(--panel-shadow)] [button&.selected_.energy-source-chevron]:[color:var(--accent)] [button&.selected_.energy-source-chevron]:[transform:rotate(90deg)] [&.solar_.energy-source-icon]:[color:#b36a00] [&.solar_.energy-source-icon]:[background:#fff4d8] [&.battery_.energy-source-icon]:[color:#16835f] [&.battery_.energy-source-icon]:[background:#e5f7ef] [&.grid_.energy-source-icon]:[color:#7658c4] [&.grid_.energy-source-icon]:[background:#f0ebff] [&>div]:[min-width:0] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:10px] [&_p]:[color:var(--text-muted)] [&_p]:[font-size:10px] [&_strong]:[display:block] [&_strong]:[margin:2px_0] [&_strong]:[font-size:19px] [&_strong]:[font-weight:650] [&_strong]:[letter-spacing:-.35px] [&_p]:[overflow:hidden] [&_p]:[text-overflow:ellipsis] [&_p]:[white-space:nowrap] [[data-theme=dark]_&.solar_.energy-source-icon]:[color:var(--text-muted)] [[data-theme=dark]_&.solar_.energy-source-icon]:[background:var(--surface-muted)] [[data-theme=dark]_&.battery_.energy-source-icon]:[color:var(--text-muted)] [[data-theme=dark]_&.battery_.energy-source-icon]:[background:var(--surface-muted)] [[data-theme=dark]_&.grid_.energy-source-icon]:[color:var(--text-muted)] [[data-theme=dark]_&.grid_.energy-source-icon]:[background:var(--surface-muted)] max-[720px]:[gap:9px] max-[720px]:[padding:12px] max-[720px]:[&_strong]:[font-size:16px] ${tone} ${selected ? "selected" : ""}`} onClick={onSelect} type="button">
        {content}
      </button>
    );
  }
  return <article className={`energy-source-card [display:flex] [min-width:0] [gap:12px] [padding:16px] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [background:var(--surface)] [box-shadow:var(--panel-shadow)] [button&]:[position:relative] [button&]:[align-items:flex-start] [button&]:[color:var(--text)] [button&]:[font:inherit] [button&]:[text-align:left] [button&]:[transition:border-color_.16s_ease,background_.16s_ease,transform_.16s_ease] [button&:hover]:[border-color:color-mix(in_srgb,var(--accent)_34%,var(--separator))] [button&:hover]:[background:color-mix(in_srgb,var(--accent-soft)_24%,var(--surface))] [button&:hover]:[transform:translateY(-1px)] [button&.selected]:[border-color:color-mix(in_srgb,var(--accent)_68%,var(--separator))] [button&.selected]:[box-shadow:0_0_0_1px_color-mix(in_srgb,var(--accent)_16%,transparent),var(--panel-shadow)] [button&.selected_.energy-source-chevron]:[color:var(--accent)] [button&.selected_.energy-source-chevron]:[transform:rotate(90deg)] [&.solar_.energy-source-icon]:[color:#b36a00] [&.solar_.energy-source-icon]:[background:#fff4d8] [&.battery_.energy-source-icon]:[color:#16835f] [&.battery_.energy-source-icon]:[background:#e5f7ef] [&.grid_.energy-source-icon]:[color:#7658c4] [&.grid_.energy-source-icon]:[background:#f0ebff] [&>div]:[min-width:0] [&_small]:[color:var(--text-muted)] [&_small]:[font-size:10px] [&_p]:[color:var(--text-muted)] [&_p]:[font-size:10px] [&_strong]:[display:block] [&_strong]:[margin:2px_0] [&_strong]:[font-size:19px] [&_strong]:[font-weight:650] [&_strong]:[letter-spacing:-.35px] [&_p]:[overflow:hidden] [&_p]:[text-overflow:ellipsis] [&_p]:[white-space:nowrap] [[data-theme=dark]_&.solar_.energy-source-icon]:[color:var(--text-muted)] [[data-theme=dark]_&.solar_.energy-source-icon]:[background:var(--surface-muted)] [[data-theme=dark]_&.battery_.energy-source-icon]:[color:var(--text-muted)] [[data-theme=dark]_&.battery_.energy-source-icon]:[background:var(--surface-muted)] [[data-theme=dark]_&.grid_.energy-source-icon]:[color:var(--text-muted)] [[data-theme=dark]_&.grid_.energy-source-icon]:[background:var(--surface-muted)] max-[720px]:[gap:9px] max-[720px]:[padding:12px] max-[720px]:[&_strong]:[font-size:16px] ${tone}`}>{content}</article>;
}

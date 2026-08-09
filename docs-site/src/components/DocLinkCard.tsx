import { ArrowRight } from "lucide-react";
import { Link } from "react-router-dom";

interface DocLinkCardProps {
  eyebrow: string;
  title: string;
  description: string;
  to: string;
}

export const DocLinkCard = ({ eyebrow, title, description, to }: DocLinkCardProps) => (
  <Link
    className="group rounded-2xl border border-line bg-surface p-5 transition hover:-translate-y-0.5 hover:border-line-strong hover:shadow-lg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
    to={to}
  >
    <p className="text-[11px] font-semibold uppercase tracking-[0.12em] text-accent">{eyebrow}</p>
    <h2 className="mt-3 text-lg font-semibold tracking-[-0.02em] text-strong">{title}</h2>
    <p className="mt-2 text-sm leading-6 text-muted">{description}</p>
    <span className="mt-5 inline-flex items-center gap-2 text-xs font-semibold text-strong">
      Read documentation
      <ArrowRight aria-hidden="true" className="transition group-hover:translate-x-0.5" size={14} />
    </span>
  </Link>
);

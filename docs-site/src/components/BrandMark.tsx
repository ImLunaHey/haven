import { House } from "lucide-react";
import { Link } from "react-router-dom";

export const BrandMark = () => (
  <Link className="flex items-center gap-3 rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-accent" to="/">
    <span className="grid size-9 place-items-center rounded-xl bg-accent text-accent-contrast shadow-sm">
      <House aria-hidden="true" size={18} strokeWidth={2.2} />
    </span>
    <span>
      <span className="block text-[15px] font-semibold tracking-[-0.01em] text-strong">Haven</span>
      <span className="block text-xs text-muted">Documentation</span>
    </span>
  </Link>
);

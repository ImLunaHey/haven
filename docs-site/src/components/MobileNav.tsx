import { NavLink } from "react-router-dom";

const links = [
  ["/", "Overview"],
  ["/getting-started", "Start"],
  ["/architecture", "Design"],
  ["/compatibility", "Support"],
] as const;

export const MobileNav = () => (
  <nav aria-label="Documentation" className="grid grid-cols-4 gap-1 border-t border-line px-3 py-2 lg:hidden">
    {links.map(([to, label]) => (
      <NavLink
        className={({ isActive }) =>
          `grid min-h-10 place-items-center rounded-lg px-1 text-center text-xs font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent ${
            isActive ? "bg-selected text-strong" : "text-muted hover:bg-hover hover:text-strong"
          }`
        }
        end={to === "/"}
        key={to}
        to={to}
      >
        {label}
      </NavLink>
    ))}
  </nav>
);

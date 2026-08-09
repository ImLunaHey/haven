import { BookOpen, Boxes, Cable, Home } from "lucide-react";
import { NavLink } from "react-router-dom";
import { BrandMark } from "./BrandMark";

const navigation = [
  { to: "/", label: "Overview", icon: Home },
  { to: "/getting-started", label: "Get started", icon: BookOpen },
  { to: "/architecture", label: "Architecture", icon: Boxes },
  { to: "/compatibility", label: "Compatibility", icon: Cable },
];

export const DocsSidebar = () => (
  <aside className="fixed inset-y-0 left-0 hidden w-64 border-r border-line bg-sidebar px-5 py-6 lg:flex lg:flex-col">
    <BrandMark />
    <nav aria-label="Documentation" className="mt-10 grid gap-1.5">
      {navigation.map(({ to, label, icon: Icon }) => (
        <NavLink
          className={({ isActive }) =>
            `flex min-h-11 items-center gap-3 rounded-xl px-3.5 text-sm font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent ${
              isActive
                ? "bg-selected text-strong shadow-sm"
                : "text-muted hover:bg-hover hover:text-strong"
            }`
          }
          end={to === "/"}
          key={to}
          to={to}
        >
          <Icon aria-hidden="true" size={17} />
          {label}
        </NavLink>
      ))}
    </nav>
    <p className="mt-auto text-xs leading-5 text-subtle">
      Local first. Protocol neutral. Honest about what is verified.
    </p>
  </aside>
);

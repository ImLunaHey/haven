import { Moon, Sun } from "lucide-react";
import type { Theme } from "../hooks/useTheme";

interface ThemeToggleProps {
  theme: Theme;
  onToggle: () => void;
}

export const ThemeToggle = ({ theme, onToggle }: ThemeToggleProps) => (
  <button
    aria-label={`Switch to ${theme === "dark" ? "light" : "dark"} appearance`}
    className="grid size-10 place-items-center rounded-xl border border-line bg-surface text-muted transition hover:border-line-strong hover:text-strong focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
    onClick={onToggle}
    type="button"
  >
    {theme === "dark" ? <Sun aria-hidden="true" size={17} /> : <Moon aria-hidden="true" size={17} />}
  </button>
);

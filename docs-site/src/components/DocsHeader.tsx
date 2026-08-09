import { BrandMark } from "./BrandMark";
import { ThemeToggle } from "./ThemeToggle";
import type { Theme } from "../hooks/useTheme";

interface DocsHeaderProps {
  theme: Theme;
  onToggleTheme: () => void;
}

export const DocsHeader = ({ theme, onToggleTheme }: DocsHeaderProps) => (
  <header className="sticky top-0 z-30 border-b border-line bg-page/90 backdrop-blur-xl">
    <div className="flex h-16 items-center justify-between px-4 sm:px-6 lg:pl-[17.5rem] lg:pr-8">
      <div className="lg:hidden">
        <BrandMark />
      </div>
      <p className="hidden text-sm text-muted lg:block">A calmer operating system for the home.</p>
      <ThemeToggle onToggle={onToggleTheme} theme={theme} />
    </div>
  </header>
);

import { Outlet } from "react-router-dom";
import { useTheme } from "../hooks/useTheme";
import { DocsHeader } from "./DocsHeader";
import { DocsSidebar } from "./DocsSidebar";
import { MobileNav } from "./MobileNav";

export const DocsLayout = () => {
  const { theme, toggleTheme } = useTheme();

  return (
    <div className="min-h-dvh bg-page text-body">
      <DocsSidebar />
      <DocsHeader onToggleTheme={toggleTheme} theme={theme} />
      <main className="min-w-0 px-4 py-8 pb-24 sm:px-6 sm:py-12 lg:ml-64 lg:px-10 lg:pb-16 xl:px-16">
        <div className="mx-auto w-full max-w-6xl">
          <Outlet />
        </div>
      </main>
      <div className="fixed inset-x-0 bottom-0 z-40 bg-page/95 backdrop-blur-xl lg:hidden">
        <MobileNav />
      </div>
    </div>
  );
};

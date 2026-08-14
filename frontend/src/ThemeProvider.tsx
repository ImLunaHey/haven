import { useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import { ThemeContext } from "./themeContext";
import type { ThemePreference } from "./themeContext";

export default function ThemeProvider({ children }: { children: ReactNode }) {
  const [preference, setPreference] = useState<ThemePreference>(
    () =>
      (localStorage.getItem("haven-theme") as ThemePreference | null) ??
      "system",
  );
  useEffect(() => {
    const media = matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const resolved =
        preference === "system"
          ? media.matches
            ? "dark"
            : "light"
          : preference;
      document.documentElement.dataset.theme = resolved;
      document.documentElement.style.colorScheme = resolved;
      document.body.dataset.theme = resolved;
    };
    apply();
    media.addEventListener("change", apply);
    localStorage.setItem("haven-theme", preference);
    return () => media.removeEventListener("change", apply);
  }, [preference]);
  const value = useMemo(
    () => ({ preference, setPreference }),
    [preference],
  );
  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}

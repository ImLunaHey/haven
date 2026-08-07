import { createContext, useContext } from "react";

export type ThemePreference = "light" | "dark" | "system";
export const ThemeContext = createContext<{
  preference: ThemePreference;
  setPreference: (preference: ThemePreference) => void;
}>({ preference: "system", setPreference: () => undefined });

export function useTheme() {
  return useContext(ThemeContext);
}

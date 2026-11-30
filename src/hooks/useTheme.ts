import { useEffect, useState } from "react";

export type ThemePreference = "light" | "dark" | "system";
type ResolvedTheme = Exclude<ThemePreference, "system">;
const STORAGE_KEY = "fuellog-theme-preference";
const isThemePreference = (value: string | null): value is ThemePreference => value === "light" || value === "dark" || value === "system";
const systemTheme = (): ResolvedTheme => window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";

export function useTheme() {
  const [preference, setPreference] = useState<ThemePreference>(() => {
    const stored = localStorage.getItem(STORAGE_KEY);
    return isThemePreference(stored) ? stored : "system";
  });
  useEffect(() => {
    const query = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => { document.documentElement.dataset.theme = preference === "system" ? systemTheme() : preference; };
    apply();
    query.addEventListener("change", apply);
    return () => query.removeEventListener("change", apply);
  }, [preference]);
  const selectTheme = (next: ThemePreference) => { setPreference(next); localStorage.setItem(STORAGE_KEY, next); };
  return { preference, selectTheme };
}

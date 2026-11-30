import type { IconName } from "../components/ui/Icon";

export type PageId = "dashboard" | "nutrition" | "food-database" | "recipes" | "meal-history" | "weight-tracker" | "analytics" | "goals" | "ai-assistant" | "settings";
export interface NavigationItem { id: PageId; label: string; icon: IconName; }
export const NAVIGATION_ITEMS: readonly NavigationItem[] = [
  { id: "dashboard", label: "Dashboard", icon: "dashboard" }, { id: "nutrition", label: "Nutrition", icon: "nutrition" },
  { id: "food-database", label: "Food Database", icon: "database" }, { id: "recipes", label: "Recipes", icon: "recipes" },
  { id: "meal-history", label: "Meal History", icon: "history" }, { id: "weight-tracker", label: "Weight Tracker", icon: "weight" },
  { id: "analytics", label: "Analytics", icon: "analytics" }, { id: "goals", label: "Goals", icon: "goals" },
  { id: "ai-assistant", label: "AI Assistant", icon: "sparkle" }, { id: "settings", label: "Settings", icon: "settings" },
];

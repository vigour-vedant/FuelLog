import { useState } from "react";
import { AppShell } from "./components/layout/AppShell";
import { ComingSoonPage } from "./pages/ComingSoonPage";
import { DashboardPage } from "./pages/DashboardPage";
import { FoodDatabasePage } from "./pages/FoodDatabasePage";
import { NutritionPage } from "./pages/NutritionPage";
import { WeightTrackerPage } from "./pages/WeightTrackerPage";
import { GoalsPage } from "./pages/GoalsPage";
import { AnalyticsPage } from "./pages/AnalyticsPage";
import { SettingsPage } from "./pages/SettingsPage";
import { NAVIGATION_ITEMS, type PageId } from "./types/navigation";
import "./App.css";

function App() {
  const [activePage, setActivePage] = useState<PageId>("dashboard");
  const activeItem = NAVIGATION_ITEMS.find((item) => item.id === activePage);
  if (!activeItem) return null;
  return <AppShell activePage={activePage} onNavigate={setActivePage} pageTitle={activeItem.label}>{activePage === "dashboard" ? <DashboardPage /> : activePage === "nutrition" ? <NutritionPage /> : activePage === "food-database" ? <FoodDatabasePage /> : activePage === "weight-tracker" ? <WeightTrackerPage /> : activePage === "goals" ? <GoalsPage /> : activePage === "analytics" ? <AnalyticsPage /> : activePage === "settings" ? <SettingsPage /> : <ComingSoonPage section={activeItem.label} />}</AppShell>;
}

export default App;

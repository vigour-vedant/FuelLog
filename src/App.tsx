import { useState } from "react";
import { AppShell } from "./components/layout/AppShell";
import { ComingSoonPage } from "./pages/ComingSoonPage";
import { DashboardPage } from "./pages/DashboardPage";
import { NAVIGATION_ITEMS, type PageId } from "./types/navigation";
import "./App.css";

function App() {
  const [activePage, setActivePage] = useState<PageId>("dashboard");
  const activeItem = NAVIGATION_ITEMS.find((item) => item.id === activePage);
  if (!activeItem) return null;
  return <AppShell activePage={activePage} onNavigate={setActivePage} pageTitle={activeItem.label}>{activePage === "dashboard" ? <DashboardPage /> : <ComingSoonPage section={activeItem.label} />}</AppShell>;
}

export default App;

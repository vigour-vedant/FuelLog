import { useState } from "react";
import "./App.css";

interface NavItem {
  label: string;
}

const NAV_ITEMS: NavItem[] = [
  { label: "Dashboard" },
  { label: "Nutrition" },
  { label: "Food Database" },
  { label: "Recipes" },
  { label: "Analytics" },
  { label: "Settings" },
];

function App() {
  const [theme, setTheme] = useState<"light" | "dark">("light");

  // Load saved theme from localStorage or system preference
  const savedTheme = localStorage.getItem("theme") as "light" | "dark";
  if (savedTheme) {
    setTheme(savedTheme);
  } else {
    const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    setTheme(mediaQuery.matches ? "dark" : "light");
  }

  const toggleTheme = () => {
    const newTheme = theme === "light" ? "dark" : "light";
    setTheme(newTheme);
    localStorage.setItem("theme", newTheme);
  };

  return (
    <div className="app">
      {/* Theme Toggle */}
      <button className="theme-toggle" onClick={toggleTheme}>
        {theme === "light" ? "☾" : "☀️"}
      </button>

      <nav className="sidebar">
        <div className="sidebar-header">
          <h2 className="app-title">FuelLog</h2>
        </div>
        <ul className="nav-list">
          {NAV_ITEMS.map((item, index) => (
            <li key={index}>
              <button className={`nav-btn ${index === 0 ? "active" : ""}`}>
                {item.label}
              </button>
            </li>
          ))}
        </ul>
      </nav>

      <main className="content">
        {/* Welcome Message */}
        <div className="welcome-card">
          <h1>FuelLog</h1>
          <p className="subtitle">Your personal nutrition tracker</p>

          <div className="welcome-text">
            <p>
              Welcome back! Take control of your health and wellness journey.
            </p>
            <ul>
              <li>Track daily nutrients</li>
              <li>Build personalized recipes</li>
              <li>Analyze your health trends</li>
            </ul>
          </div>
        </div>

        {/* Dashboard Stats (Placeholder) */}
        <div className="stats-grid">
          <div className="stat-card">
            <span className="stat-label">Daily Water</span>
            <span className="stat-value">8 glasses</span>
          </div>
          <div className="stat-card">
            <span className="stat-label">Protein Goal</span>
            <span className="stat-value">120g / 150g</span>
          </div>
          <div className="stat-card">
            <span className="stat-label">Calories</span>
            <span className="stat-value">1,850 / 2,400</span>
          </div>
        </div>

        {/* Navigation Bar */}
        <nav className="main-nav">
          {NAV_ITEMS.map((item, index) => (
            <button
              key={index}
              className={`nav-btn ${index === 0 ? "active" : ""}`}
              onClick={() => console.log("Navigate to", item.label)}
            >
              {item.label}
            </button>
          ))}
        </nav>
      </main>
    </div>
  );
}

export default App;

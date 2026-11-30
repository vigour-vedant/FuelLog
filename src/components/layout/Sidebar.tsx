import { useTheme, type ThemePreference } from "../../hooks/useTheme";
import { NAVIGATION_ITEMS, type PageId } from "../../types/navigation";
import { Icon } from "../ui/Icon";
import { NavItem } from "../ui/NavItem";

interface SidebarProps { activePage: PageId; onNavigate: (page: PageId) => void; }
const themeOptions: Array<{ value: ThemePreference; label: string }> = [{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }, { value: "system", label: "System" }];
export function Sidebar({ activePage, onNavigate }: SidebarProps) {
  const { preference, selectTheme } = useTheme();
  return <aside className="sidebar"><div className="brand"><div aria-hidden="true" className="brand-mark"><svg viewBox="0 0 32 32" fill="none"><path d="M16 4.5c-4.8 5.1-8.1 9-8.1 13.6A8.1 8.1 0 0 0 16 26.2a8.1 8.1 0 0 0 8.1-8.1C24.1 13.5 20.8 9.6 16 4.5Z" fill="currentColor" opacity=".95"/><path d="M12.3 18.7c0 2.1 1.5 3.9 3.5 4.3" stroke="white" strokeWidth="2.1" strokeLinecap="round"/></svg></div><div><strong>FuelLog</strong><span>Personal nutrition</span></div></div><nav aria-label="Primary navigation" className="sidebar-nav">{NAVIGATION_ITEMS.map((item) => <NavItem key={item.id} {...item} active={activePage === item.id} onClick={() => onNavigate(item.id)} />)}</nav><div className="theme-control"><div className="theme-heading"><Icon name="appearance" size={16} /><span>Appearance</span></div><div aria-label="Theme preference" className="theme-options" role="group">{themeOptions.map((option) => <button aria-pressed={preference === option.value} className="theme-option" data-selected={preference === option.value} key={option.value} onClick={() => selectTheme(option.value)} type="button">{option.label}</button>)}</div></div></aside>;
}

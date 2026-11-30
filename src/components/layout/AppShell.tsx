import type { ReactNode } from "react";
import type { PageId } from "../../types/navigation";
import { Sidebar } from "./Sidebar";
import { TopBar } from "./TopBar";
interface AppShellProps { activePage: PageId; children: ReactNode; onNavigate: (page: PageId) => void; pageTitle: string; }
export function AppShell({ activePage, children, onNavigate, pageTitle }: AppShellProps) { return <div className="app-shell"><Sidebar activePage={activePage} onNavigate={onNavigate} /><div className="app-workspace"><TopBar pageTitle={pageTitle} /><main className="page-content">{children}</main></div></div>; }

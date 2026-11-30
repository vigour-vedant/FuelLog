interface TopBarProps { pageTitle: string; }
export function TopBar({ pageTitle }: TopBarProps) { return <header className="top-bar"><span className="top-bar-title">{pageTitle}</span></header>; }

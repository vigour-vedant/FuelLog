import { Icon, type IconName } from "./Icon";
interface NavItemProps { active: boolean; icon: IconName; label: string; onClick: () => void; }
export function NavItem({ active, icon, label, onClick }: NavItemProps) { return <button aria-current={active ? "page" : undefined} className="nav-item" data-active={active} onClick={onClick} type="button"><Icon name={icon} /><span>{label}</span></button>; }

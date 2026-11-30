import type { ReactNode } from "react";
export type IconName = "analytics" | "appearance" | "dashboard" | "database" | "goals" | "history" | "nutrition" | "recipes" | "settings" | "sparkle" | "weight";
interface IconProps { name: IconName; size?: number; }
const paths: Record<IconName, ReactNode> = {
  dashboard: <><rect x="3" y="3" width="7" height="7" rx="1" /><rect x="14" y="3" width="7" height="7" rx="1" /><rect x="3" y="14" width="7" height="7" rx="1" /><rect x="14" y="14" width="7" height="7" rx="1" /></>,
  nutrition: <><path d="M12 21c4.5-3 7-7.1 7-12-4.6.1-8.5 2.6-10.2 6.5C7 13.8 6.5 11.4 5 10c-1.2 4.9 1.5 9.2 7 11Z" /><path d="M8.8 15.5c1.8-2.2 4.4-4 7.7-5.2" /></>,
  database: <><ellipse cx="12" cy="5" rx="8" ry="3" /><path d="M4 5v7c0 1.7 3.6 3 8 3s8-1.3 8-3V5M4 12v7c0 1.7 3.6 3 8 3s8-1.3 8-3v-7" /></>,
  recipes: <><path d="M8 3h8l2 5-3 2v11H9V10L6 8l2-5Z" /><path d="M9 3v4h6V3M10 14h4M10 17h4" /></>,
  history: <><path d="M3 12a9 9 0 1 0 2.6-6.4L3 8M3 3v5h5M12 7v5l3.5 2" /></>,
  weight: <><rect x="4" y="4" width="16" height="16" rx="4" /><path d="M8 10a4 4 0 0 1 8 0M12 10l2-2" /></>, analytics: <><path d="M4 19V5M4 19h16M7 15l4-4 3 2 5-6" /></>,
  goals: <><circle cx="12" cy="12" r="8" /><circle cx="12" cy="12" r="3" /><path d="m16 8 4-4" /></>, sparkle: <><path d="m12 3 1.5 5.1L18 10l-4.5 1.9L12 17l-1.5-5.1L6 10l4.5-1.9L12 3Z" /><path d="m19 16 .7 2.3L22 19l-2.3.7L19 22l-.7-2.3L16 19l2.3-.7L19 16Z" /></>,
  settings: <><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1-2.1 2.1-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5v.2h-3v-.2a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1-2.1-2.1.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H5.3v-3h.2a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.9l-.1-.1 2.1-2.1.1.1a1.7 1.7 0 0 0 1.9.3 1.7 1.7 0 0 0 1-1.5v-.2h3v.2a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1 2.1 2.1-.1.1a1.7 1.7 0 0 0-.3 1.9 1.7 1.7 0 0 0 1.5 1h.2v3h-.2a1.7 1.7 0 0 0-1.5 1Z" /></>, appearance: <><circle cx="12" cy="12" r="8" /><path d="M12 4a8 8 0 0 0 0 16V4Z" /></>,
};
export function Icon({ name, size = 20 }: IconProps) { return <svg aria-hidden="true" className="icon" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round">{paths[name]}</svg>; }
